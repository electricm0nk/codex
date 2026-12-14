---
canonical: true
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
date: 2026-12-06
status: planning — schema only; no receipt yet
---

# STC-47 Receipts

§1 holds the receipts the closure scripts append (architecture truth-up and its claims critic at E7.3; graphify
at E7.4). §2 defines the per-cycle receipt every dispatched card writes (`workflow-instruction.md §7`). §2 ends
at the line `<!-- end of schema -->`; the script generator copies §2 up to that line and nothing after it.

## 1. Closure-script receipts

Each block is appended **under the heading `## 3. Appended blocks`**, never inside §2.

(no receipts yet)

## 2. Per-cycle receipt (every dispatched card)

**Path:** `artifacts/<epic>/<card-id>_cycle_receipt.md`, where `<epic>` is `cycle_0` for C0, C1 and
`epic_0`, `epic_4`, `epic_5`, `epic_6`, `epic_7` for E0, E4, E5, E6, E7. Evidence beside it under `artifacts/<epic>/<card-id>/`.

**Schema** (every field present; "n/a" with a reason where a field does not apply):

```markdown
# Cycle <card-id> — <epic> / <text>

- **Card ID:** <card-id>   **Run:** <run id>   **Models (build / refuters / fold / close):** <text>
- **RETRO_ACTOR:** stc47-<card-id>-<stage>   **Lane / tree:** <lane> / <path>
- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Tokens held:** <list>
- **Files touched:** <list>
- **FILES YOU OWN closure check:** <callers, registrations, second call sites listed before the first write>
- **Scout refresh:** <path>; read at <sha>; <n> claims of the earlier plan moved
- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
- **GREEN (same command, output, `N passed` line):** <text>
- **Figures:** <value> — <text> — <the exact command> — <scope>
- **Row-count command output:** <the literal output of the count run on this card's own artifact>
- **Population (a card with one):** <n> rows owned in `artifacts/epic_0/e0.3/populations.tsv`; <n> left after the fold; <the exact command>
- **Tests added, with their inventory rows:** <paths>
- **Saved-shape check (a card that changes a saved file):** <the old-file test and its `N passed` line>
- **Names and content:** the name scan's output on this card's commits; no book content, no sample name or content, no guarded word in this receipt or the commits
- **Build scope verified, once:** the exact command run in each workspace touched, its scope, the log path, the SHA and the host (`guest test-01` / `guest test-02`, or `local: <reason>`); every `test result: FAILED` attributed to its `Running` line by name
- **Identifier audit:** OK_NO_BUNDLE_TAGS | <list>
- **Wired-integration four-check audit:** OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS, or the hits
- **Read (screen, print, import, comparison and census cards):** <what was run and read>
- **Refuters:** criterion: <path>, refuted yes | no, <n> points. damage: <path>, refuted yes | no, <n> points. Fix rounds: <n>
- **Movement, four buckets:** closure / reclassification / reachability / measurement-correction
- **Rulings and defaults applied:** <decisions.md section or D-id, and the alternative not taken>
- **Does not cover:** <the shapes this proof does not exercise, with the population and its denominator>
- **Status:** complete | partial | blocked-escalated
- **Remainder (partial only):** <every remaining item by sub-cause; the populations sum to the total>
- **Retro events emitted:** <types and counts, or "none">
- **Discovered cards:** <ids and one line each; the lead adds them to the board>
- **Next-cycle plan:** <text>
```

**MC receipts add:** the epic's retro summary, the lane sweep's found and removed counts, and the four-check audit
over the whole epic's diff. E0.MC, E5.MC, E6.MC and E4.MC add the difference-count line (`decisions.md §6`). A receipt that applies an
operator reply quotes it verbatim with its date.

A receipt that lacks any of `closure check`, `RED`, `Does not cover`, `Refuters` fails the lead's check when the card returns.

<!-- end of schema -->

## 3. Appended blocks

### STC-47 E7.3 architecture truth-up (DRAFT, 2026-12-13, branch `stc47/e7p-arch` from `stc47/batch1` `983a4e832f`)

Command: `BUNDLE=STC-47 RECEIPTS_MD=docs/stc/stc-47-pcgen-import/receipts.md INTEGRATION_TARGET=origin/develop BUNDLE_DIR=docs/stc/stc-47-pcgen-import bash scripts/architecture-truth-up.sh --force`. Exit 0; the tool appended the block below.

- `origin/develop`, not `develop`: the local `develop` stood at `dbf1b52b66`, behind `origin/develop` `30ede50949` (`git rev-parse develop origin/develop`). The first run, a dry run against the local `develop`, reported `diff path count: 68045` and one finding, `MISSING: tests/fixtures/rules_core/declared-prestige-save-shapes.json` (cited by `status.md`; the file moved to `data/class_saves/` in `dbc51ae956`). That citation is fixed in this branch.
- `--force`: the tree held this card's own page edits, uncommitted, when the tool ran.
- `docs_touched: []` is the tool's known defect, not a finding: its index parser expects `||` row delimiters, and `docs/architecture/README.md` uses `|`, so it maps no path to a page (STC-46 E7.3 recorded the same). By hand, this card touched four pages: `pcg-import.md`, `rules-engine.md` (§3g), `persistence.md` and `status.md` (`git diff --name-only origin/stc47/batch1...HEAD -- docs/architecture`).
- Open for E7.3: the lead runs the tool again at the merged head and appends its block. Command as above, with the merged head's SHA.

### STC-47 E7.3 claims self-check (DRAFT; the read-only `opus` refuter has not yet read it)

Every line added to the four pages was read as a claim and checked by `git grep -n` or by reading the function. Checked claims with file:line: `/home/ubuntu/cargo-target/stc47-handoff/tail/arch-claims.md` (outside the repo). Own lines removed or corrected before commit: 7; older `status.md` claims found stale and corrected: 2 (each listed there). Open claims: 0. Open for E7.3: the lead dispatches the card's second `opus` agent (read-only) and records its verdict here as the critic's receipt (the line E7.3's acceptance awk reads).

- cycle_id: 2026-12-13T09:10:03Z
  row_or_kind: architecture:truth_up
  bundle: STC-47
  branch: 983a4e832fb99d7b6d201d33640c8d84a13f03cd
  integration_target: origin/develop
  branch_tip_before: 983a4e83
  branch_tip_after: 983a4e83
  diff_path_count: 64694
  docs_touched: []
  stub_graduations: []
  stub_regressions: []
  obsolete_removals: 0
  cited_path_check: pass
  relative_link_check: pass
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: no architecture impact — diff is outside architecture scope

### STC-47 tail close (lead, 2026-12-13): the board closed under decisions §7.13 to §7.15

Code: `stc47/batch1` at `3dc9117b4c`, merged into `tranche-47`. Every stage of the full set is green there (45 stages in
full run 5 at `136a666f8e` plus 8 rerun at `3dc9117b4c`; between the two only docs and floors changed;
`artifacts/tail/integration-report-5.md`, `artifacts/tail/triage-run-5.md` §1). Difference rows 436
(`cat tests/fixtures/pcg_characters/difference-count.txt`). Test lines below were read from run 5's logs with
`grep -h -E '^test .*<name>.* \.\.\. ok' <run-5 logs> | sort -u`.

- **Complete (13), evidence in `artifacts/tail/triage-run-5.md` §3.1:** E4.13c, E4.13p, E4.13i, E4.13n4, E4.13n5,
  E4.8, E4.11, E5.2, E5.3, E5.4 as listed there; and:
  - **E4.13n1, the named tests:** engine `rules_core::pilot_compute_corpus::weapon_line_per_copy_tests::the_sheet_melee_and_ranged_lines_are_base_attack_ability_and_size_per_iterative_attack ... ok`,
    `iterative_attack_row_tests::iterative_attacks_follow_the_base_attack_bonus_for_a_table_weapon ... ok` and
    `..._for_a_corpus_weapon ... ok`; adapter `pf1_adapter::tests::the_melee_and_ranged_lines_and_their_misc_parts_reach_the_adapter_output ... ok`;
    the print test `print::blocks::print_pf_blocks::print_pf_blocks_parts_print_the_engine_rows_as_they_are ... ok`
    (its doc comment: "the Melee line prints every attack the engine states (`combat.baseline_melee_iterative_attack.<n>`)",
    `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs:518-522`). 0 rows (`LEFT E4.13n1`).
  - **E4.13n2:** see its cycle receipt's close section (`artifacts/epic_4/E4.13n2_cycle_receipt.md`).
  - **E5.1:** see its cycle receipt's close section (`artifacts/epic_5/E5.1_cycle_receipt.md`).
- **Moved to STC-48 (14), rows left per card in `triage-run-5.md` §3.2 (`LEFT <id>`; total 436):** E4.13b 19,
  E4.13d 13, E4.13e 89, E4.13f 21, E4.13g 68, E4.13h 17, E4.13j 7, E4.13k 3, E4.13l1 100, E4.13l2 59, E4.13m 7,
  E4.13o 16, E4.13q 1, E4.13 16. Packets R1 to R7 (`forward-scope-register.md` §8).
- **Moved to STC-48 R10 (5), the run gaps of `triage-run-5.md` §3.3:** E4.4 (UI smoke row `import-errors-section`,
  `pcg_sample_dir_import::every` with a sample folder), E4.5 (UI smoke rows `import-errors-section`,
  `import-report-decline`), E4.6 (the 38-sample read: `pcg_line_census.py --check` prints `sample_files=not read`),
  E4.7 (the local potion-name read; its cycle receipt's close section), E4.12 (UI smoke row
  `load-restore-starter-characters`). Their cargo and census parts pass (`triage-run-5.md` §3.3).
- **Not set:** E7.1 to E7.6.

#### E5.MC (closure card)

The non-cargo parts of its one command, run on `tranche-47` after the merge of `3dc9117b4c` (log
`/home/ubuntu/cargo-target/stc47-handoff/closure/mc-noncargo.log`, outside the repo):

```
$ awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' apps/desktop/src-tauri/src/pf1_adapter.rs
10
$ grep -c 'waits on the operator' apps/desktop/src-tauri/src/pf1_adapter.rs
0
$ eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"; python3 scripts/oracle_harness/monster_class_census.py --check --tsv docs/stc/stc-47-pcgen-import/artifacts/epic_0/monster-kit-classes.tsv
all-pathfinder: monster-typed=54 kit-granted=20 racial-hit-dice=1869 either=1939 first-three=3 of 1939 rows=2143 either-names=1928 first-three-in-either=2 race-mod-copy-lines-dropped=0
paizo-only: monster-typed=43 kit-granted=20 racial-hit-dice=1809 either=1868 first-three=3 of 1868 rows=1995 either-names=1859 first-three-in-either=2
exit=0
$ git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes
name-terms: stdin 744150 lines, 0 hits
```

The card's text names `--check` without `--tsv`; the script requires `--tsv` (`usage: ... --tsv TSV`, exit 2), so the
committed census file is passed. The name clause reads `origin/tranche-47`, which held this branch only after the
push; it was run on `HEAD` before the push. The cargo part (`tabled_caster`) was not run here: run 5's logs hold 9
distinct `tabled_caster` lines, all `ok`, 0 `FAILED`. The full-gate output with every `FAILED` line attributed is
`artifacts/tail/integration-report-5.md` and `triage-run-5.md` §1. Status: complete.

#### E4.MC (closure card)

G-E4 and the non-cargo gate parts of DoD rows 1 to 6, same log and head as E5.MC:

| Clause | Command | Output | Verdict |
|---|---|---|---|
| DoD 1: the committed count is 0 | `cat tests/fixtures/pcg_characters/difference-count.txt` | 436 | **moved** (R1 to R7; §7.15: 0 rows not moved) |
| DoD 1: ruled rows only for the seven rulings | the DoD 1 awk over `explained*.tsv` | 179 | **superseded**: D-41 and §7.11 answer 1 widened the rulings; the citation awk of `triage-run-5.md` §4 prints 0 and `ruled_rows.py --check` exits 0 (189 ruled rows: 177 sheet, 12 import) |
| DoD 1: `missing-traits.tsv` | `test -s docs/stc/stc-47-pcgen-import/artifacts/epic_0/missing-traits.tsv` | exit 0 | pass |
| DoD 2: `STILL_REFUSED` is gone | `grep -rn 'STILL_REFUSED' apps/desktop/src-tauri/src \| awk 'END{print NR}'` | 0 | pass |
| DoD 2 and the local-sample table: 38 samples | needs `CODEX_SAMPLE_DIR` | not run | **moved** (R10) |
| DoD 3: UI smoke rows | needs Xvfb | not run | **moved** (R10) |
| DoD 4 | `python3 -I scripts/pcg_line_census.py --check` | `rows=89 lines=6775 oracle_files=48 (refused 2) sample_files=not read right=82 custom-wrong=0 custom-right=7 dropped=0`, exit 0 | pass; the sample read **moved** (R10) |
| DoD 5 | `python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox`; `python3 scripts/book_census.py --check` | exit 0; `rows=186 pcc_total=339 difference=153 ... our_folders=40 mapped_rows=40`, exit 0 | pass |
| DoD 6: the name stands in no file outside the D-24 list | the DoD 6 `git grep` and awk | 0, and 1 starter file | pass |
| DoD 6: blacklist | `grep -q -i 'starter character' docs/governance/ogl-pi-blacklist.md` | exit 0 | pass |
| DoD 6: the name gate | `git diff origin/develop...HEAD \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes` | `744150 lines, 0 hits` | pass (on `HEAD` before the push) |
| Census: names and matching | `python3 -I scripts/equipment_name_census.py --check --pcgen-data "$PCGEN_CORPUS_ROOT" --out-dir <scratch>` | `list (a): 0 rows of 8468 ...`, exit 0 | pass |
| Every E4 card complete | `awk -F'\|' '$2 ~ /^ E4\./ && $5 !~ /^ complete *$/' kanban.md \| awk 'END{print NR}'` | 0 | pass (19 of them moved) |
| The widest build scope, every `FAILED` attributed | run 5 | `artifacts/tail/integration-report-5.md` | pass (green at `3dc9117b4c`) |

The cargo parts (DoD 1 to 6) were not run here; run 5's logs hold `every_committed_character_imports_with_no_import_errors`
1 ok, `import_report_` 6 ok, `the_two_new_books_items_resolve` 1 ok, `starter_seed` 36 ok, 0 `FAILED` (distinct lines).
The STC-46 merge test (`git merge-base --is-ancestor origin/tranche-46 origin/develop`) exits 128: the ref is deleted. STC-46's merge commit `9eb6b6cbec` is in `origin/develop` and in this branch (`git merge-base --is-ancestor 9eb6b6cbec origin/develop` and `... HEAD`, both exit 0). The four-check audit was not run by this close. Status: complete, with the count-0 and
local-sample clauses moved (decisions §7.15).

**Does not cover:** a `.pcg` outside the 62 builds of the committed set; the 38 local samples; the UI smoke rows.

### STC-47 E7.3 architecture truth-up at the head of `tranche-47` (`d1284d48a1`, 2026-12-13)

Command: `BUNDLE=STC-47 RECEIPTS_MD=docs/stc/stc-47-pcgen-import/receipts.md INTEGRATION_TARGET=origin/develop BUNDLE_DIR=docs/stc/stc-47-pcgen-import bash scripts/architecture-truth-up.sh --force`, exit 0 (a `--dry-run --force` first printed `diff path count: 64702 (in arch scope: 321, out of scope: 64381)`, `cited-path check + relative-link check both pass`). `origin/develop` because the local `develop` is behind it (`git rev-parse develop origin/develop`: `dbf1b52b66`, `30ede50949`). `--force` because the tree held this step's uncommitted E7.1 docs (none under `docs/architecture`). `docs_touched: []` is the tool's known index-parser defect (the draft block above); the pages this package changed are 5: `git diff --name-only origin/develop...HEAD -- docs/architecture` (pcg-import, persistence, release-pipeline, rules-engine, status). The tool appended the block below. Supersedes the DRAFT truth-up block above.

- cycle_id: 2026-12-13T15:02:51Z
  row_or_kind: architecture:truth_up
  bundle: STC-47
  branch: d1284d48a169b7c2e1c7ba47658d7b80c0ae7e50
  integration_target: origin/develop
  branch_tip_before: d1284d48
  branch_tip_after: d1284d48
  diff_path_count: 64702
  docs_touched: []
  stub_graduations: []
  stub_regressions: []
  obsolete_removals: 0
  cited_path_check: pass
  relative_link_check: pass
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: no architecture impact — diff is outside architecture scope

### STC-47 E7.3 claims critic (2026-12-13, read-only pass over every added line, at `tranche-47` `d1284d48a1`)

The critic read every line the package added to `docs/architecture` (`git diff origin/develop...HEAD -- docs/architecture | grep '^+' | grep -v '^+++' | awk 'END{print NR}'` -> 231 at `d1284d48a1`) as a claim and checked it in the code at this head. The code at this head equals `origin/stc47/batch1` `3dc9117b4c` (`git diff --name-only origin/stc47/batch1 HEAD -- src crates apps scripts | awk 'END{print NR}'` -> 0) and the draft's base `983a4e832f` (the same with `983a4e832f` -> 0).

- **Names.** Every backticked token in the added lines (265 distinct) was looked up: paths by `git ls-files`, identifiers by `git grep -F` over `src crates apps scripts data/class_saves tools schemas .github`. Not found: 0 code names. The 23 tokens not found are commit ids, branch names, version strings and the two seed ids (not code), plus `SfChoicesDto.ability_increases` / `.skill_ranks`, `reportRoute.ts` and `spellcasting.rs`, each found under its field or full path (`sf_choices.rs:116,121`; `apps/desktop/src/feedback/reportRoute.ts`; `src/rules_core/pilot_compute/spellcasting.rs`).
- **Statements checked by reading the code at this head** (with the draft's 60-row list, `/home/ubuntu/cargo-target/stc47-handoff/tail/arch-claims.md`, whose line numbers hold because no code changed): the three load holders (`git grep -n 'SheetLoad::hold' -- src apps crates`: `character_hub.rs:3190`, `recomputeCharacter.rs:118`, `pilot_compute_corpus.rs:194`, the rest tests); `carried_load`'s fallback (`pilot_compute_corpus.rs:1144-1155`); at most four attacks (`:976` `.min(4)`); no casting block above level 20 (`spellcasting.rs:708`); `find`'s order and its tie rule (`sheet_rule.rs:1388-1404`); `resolve_monster` (`generic_class_chassis.rs:257`); the PF load migration (`local_store.rs:175`); the SF increase id and selection (`sf_level_up.rs:184-193`); `skill_ranks` replacing allocations (`sf_choices.rs:348`); `MAX_BODY_BYTES` 8 KiB and the 32-character version (`report_api.rs:12,162`); the seventh seed and its rewrite switch (`character_hub.rs:2524,2529,2782`, `27869`); the `LANGUAGE`, `TABNAME`, `NOTE`, `AUTOSORTGEAR` key rules (`map.rs:77,94,110,150`); the prestige census 74 (`awk -F= '/^BASELINE_CENSUS_PRESTIGE_MIX_COMPUTED=/{print $2}' scripts/verify-baselines.env` -> 74; run 5's `class-census.log` line 2 `prestige_mix_computed=74`); the version stamp `VERSION="0.47.${GITHUB_RUN_NUMBER}"` (`publish-tester-release.yml:129`) and the three version files at `0.47.0`; 16 `retire in 0.48` lines and 0 `retire in 0.47`.
- **Corrected (1).** `rules-engine.md` §3g said the skills, max Dexterity, Armor Class and the class armour gate read the one held load. At this head the mutation commands (`mutate_saved_character_gated_at_root`, `pf1_adapter.rs:1144`) and the create, clone and import responses hold no load (the grep above: no hold on those paths), so their snapshot weighs by `carried_load`'s fallback. The sentence now says "while it is held" and names that limit as open in STC-48 R11 (tail review T-1).
- **Corrected (3).** The three `Last verified` lines said `stc47/batch1` ... DRAFT; they now name `tranche-47` `d1284d48a1`.
- **Removed:** 0. **Open claims: 0.**
- **Does not cover:** each row of the `pcg-import.md` key table other than the four named was not re-read against `map.rs`; the draft's line numbers were trusted where the name was found; the `release-pipeline.md` history line (version advances before 0.46) was not re-derived; no claim was checked by running the app.

### STC-47 E7.2 release notes, final (2026-12-13, at `tranche-47` `d1284d48a1` plus this step's edits)

- **Acceptance (verbatim):** `test "$(grep -c 'STC-47 INTERIM NOTES' docs/stc/stc-47-pcgen-import/release-notes.md)" = 0 && test "$(python3 tools/release/resolve_release_notes.py --repo-root .)" = docs/stc/stc-47-pcgen-import/release-notes.md && python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-47-pcgen-import/release-notes.md && echo E7_2_OK`
- **Output (after the edits below; the same output before them):**
  ```
  {"status": "ok", "errors": [], "tranche_id": null, "channel": null, "release_notes_path": "docs/stc/stc-47-pcgen-import/release-notes.md", "spec_domain": null, "required_sections_found": ["Summary", "User-Visible Changes", "Defects Fixed", "Operational Notes", "Verification Evidence", "Known Issues", "Update Eligibility"]}
  E7_2_OK
  ```
  `grep -c -i 'placeholder' docs/stc/stc-47-pcgen-import/release-notes.md` -> 0. The pointer: `python3 tools/release/resolve_release_notes.py --repo-root .` -> `docs/stc/stc-47-pcgen-import/release-notes.md` (D-19 holds; no rebase in this step).
- **What the acceptance did not name and this step fixed:** the Summary now says plainly that 436 difference rows moved to STC-48 (packets R1 to R7). Known Issues listed R4-7, R4-8 and R4-9 as open; the tail fixed them (`artifacts/tail/review-run-5.md` §1), so they left the list. The tail review's T-1 to T-6 (R11) were missing and were added. A path outside the repo was replaced by the repo copy (`artifacts/tail/merge-run-5.md`). "Checks not run" said `verify.sh --full` had not run past batch 4; run 5 was a full run, so the line now names what did not run: the local sample reads, `--release`, and the three UI smoke rows with E7.1's result (below).
- **Status:** complete.

### STC-47 E7.1 forward scope and retrospective (partial: the scan's `--release` run and the sweep come later; 2026-12-13)

**Not complete.** This block covers step 2 (forward scope), step 3 (the retrospective) and the three UI smoke rows of the scan. The `--release` run and the sweep (step 4) and the card's one-command acceptance are not in it.

- **Forward scope (a) to (f)**, each where the card says:
  - (a) `../stc-48-intake.md` item 5: the monster, kit and racial-hit-dice classes past the first three, with E0.1's count and its command (`python3 -I scripts/oracle_harness/monster_class_census.py --check --tsv docs/stc/stc-47-pcgen-import/artifacts/epic_0/monster-kit-classes.tsv`, exit 0: `all-pathfinder: monster-typed=54 kit-granted=20 racial-hit-dice=1869 either=1939 ... first-three-in-either=2`; first-party folder `either=1868`). `grep -n -i 'monster classes, kit classes' docs/stc/stc-48-intake.md | awk 'END{print NR}'` -> 1.
  - (b) not this card (the lead, §11 step 9).
  - (c) `../stc-48-intake.md` items 1 and 3: C1's 0.48 target recorded (`git grep -n -i 'retire in 0\.48' -- scripts src apps crates tools | awk 'END{print NR}'` -> 16; `0\.47` -> 0), and that the decision recurs at 0.48 if the testers have not upgraded.
  - (d) `../stc-48-intake.md` item 2: the 121 books open (`awk -F'\t' 'NR>1 && $1=="paizo"{p++; if($4=="none")u++} END{print p,u}' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv` -> `158 121`); STC-48 not opened (`test -d docs/stc/stc-48-*/ && echo opened || echo not-opened` -> `not-opened`).
  - (e) F-5 stays open: `grep -c 'Pack B receipt confirmed' docs/stc/stc-47-intake.md` -> 0. The operator was not asked in this step.
  - (f) `../stc-47-intake.md` item 9: corrections 1 and 2 of `decisions.md §10` filed (correction 1's line was already fixed at authoring, `c820d640df`; the filing records it).
  - `forward-scope-register.md` §6 corrected (item 4 is the epic, item 5 the monster classes) and §9 added: every §3 and §4 condition checked by its command. The 436-row list was filed by the board step (§8).
- **Retrospective.** `docs/retro/pcgen-import-retrospective.md` read against the tail's triage, close-out and review (`artifacts/tail/triage-run-5.md`, `closeout-run-5.md`, `review-run-5.md`): section 4a added (the tail, rows 504 -> 436 all real closure, the move to STC-48, the guest disk incident, the UI smoke rows and this step's run); "70" corrected to 68 (`triage-run-5.md` §0); the draft mark and the stale "not covered" lines updated. Cited from `references/README.md` (`grep -q pcgen-import-retrospective docs/stc/stc-47-pcgen-import/references/README.md` exit 0), in the same commit. `retro.py summary` was not re-run: the section 1 figures are the board close's.
- **UI smoke rows, run once on this box by the lead's order** (`/usr/bin/Xvfb` present; `pgrep -c cargo` -> 0 before the start): `cd apps/desktop && RUN_DESKTOP_AGENT=closure node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline,load-restore-starter-characters --out /home/ubuntu/cargo-target/stc47-handoff/closure/ui-smoke`. Result per row (`results.json`): `import-errors-section` not-run, `import-report-decline` not-run, `load-restore-starter-characters` not-run, reason `not executed`. The runner: `run.mjs: app launched but no UI probe report arrived within 180000ms`. The app's launch log also reads `Failed to seed default character: starter character '<the imported starter>' did not compute (warnings: [three gear modifier lines "not applied: ... is not a ... offered on ..."]; left out: []); not seeding`, and the isolated root held 6 characters at the end, not 7. Logs: `/home/ubuntu/cargo-target/stc47-handoff/closure/ui-smoke.log`, `ui-smoke-tauri-dev.log` (outside the repo). **Recorded as moved, not fixed:** STC-48 packet R10, two lines (the rows; the starter that does not seed), in `../stc-48-intake.md` item 4 and `forward-scope-register.md` §8. Neither stops the merge or the three-system build (`decisions.md` §7.14), so neither is fixed here.
- **Status:** not set (E7.1 stays open for its `--release` run, its sweep and its acceptance).


- cycle_id: 2026-12-14T01:51:44Z
  row_or_kind: graphify:update
  bundle: STC-47
  branch: b11a3ce3297e06058ca74050ed735bfec93da526
  integration_target: tranche-47
  branch_tip: b11a3ce3
  graphify_exit_code: 0
  outcome: success
  wall_clock_seconds: 1396.6
  log_path: graphify-out/.truth-up-run-2026-12-14T01:51:44Z.log
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: graphify succeeded

### STC-47 E7.1 sweep (2026-12-13)

- Source: `/home/ubuntu/cargo-target/stc47-handoff/closure/sweep-receipt.md` (outside the repo). Merge proof: `git merge-base --is-ancestor origin/stc47/batch1 origin/tranche-47` exit 0.
- Found 53 stc47 worktrees (`git worktree list | awk '/\/stc47-/{n++}END{print n+0}'`), 53 local branches, 51 origin branches. Removed 52 worktrees, 52 local branches, 51 origin branches. Kept: `stc47/mix` (3 plus lines in `git cherry origin/tranche-47 stc47/mix`). Disk used 527G to 361G (`df -h /`).
- Release check and UI smoke rows: not run to the end; moved to STC-48 R10 (decisions §7.16).

### STC-47 E7.4 graphify (2026-12-14)

- graphify ran at b11a3ce329 (tree clean, `git rev-parse HEAD` = `git rev-parse origin/tranche-47`, checked before the run). Gate: `scripts/graphify-update.sh`, exit 0, 1396.6 s; the block above (`row_or_kind: graphify:update`) is its receipt.
- Nodes: 62801 before and 62801 after (`python3 -c "import json;print(len(json.load(open('graphify-out/graph.json'))['nodes']))"`). No `--force`, no `graphify update`. The node-count guard did not fire.

### STC-47 E7.5 pull request and publish (2026-12-14)

- PR 448 tranche-47 into develop, merge commit b11a3ce329 (`gh pr view 448 --json mergeCommit`), all 11 checks green. Publish run 49177883559 at that commit: success (`gh run view 49177883559 --json jobs`): Stamp, Test before publish, linux, macos, Finalize success; windows skipped (develop builds it on test and main). Receipt outside the repo: `/home/ubuntu/cargo-target/stc47-handoff/closure/e7.5-receipt.md`.

### STC-47 E7.6 next trees (2026-12-14)

- origin/develop merged into `.worktrees/tranche-48` (head a4fc9e7994) and `.worktrees/tranche-49` (head 84b5585020); both clean before, no conflicts, no copy on origin so nothing pushed. Acceptance printed E7_6_OK. Not checked: no build or test in those trees. Receipt: `/home/ubuntu/cargo-target/stc47-handoff/closure/e7.6-receipt.md`.
