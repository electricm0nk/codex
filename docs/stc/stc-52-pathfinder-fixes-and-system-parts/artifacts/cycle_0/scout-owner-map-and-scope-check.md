> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `owner-map-and-scope-check`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# Scout: owner map, write-scope check, split plan (intake rulings 1, 4, 6)

Read at `<the tranche-52 worktree>`, HEAD `6e652fbbff3` (`git rev-parse HEAD`). Nothing was built or tested. All commands run from that folder.
`$D` = `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/owner-map-draft`. It holds a working draft, not a repo file:
`owner-map.toml` (the map), `owner_map.py` (count, place, dump, check), `replay.py`, `replay2.py`, `facts.py` (the measures).
"Part" = a named set of files that one session may write alone. "Shared" = files several parts need; one owner at a time.
"Join" = the single step after the book sessions that runs the whole-tree generators.

## 1. What the code does today

**No owner map and no scope check exist.**
- `scripts/receipt_return_check.py:30` refuses a changed file outside a card's `files_you_own.txt` (exact paths, one card, after the work, needs the receipt and `kanban.md`). It takes no glob and no part name. It works on `base..sha`, so it sees no uncommitted file.
- `scripts/files_you_own.py` lists the files a symbol reaches. It is a closure tool, not an owner tool.
- `scripts/cycle_scope_gate.py` has a near name but counts work units. Not reusable here.
- `scripts/git-hooks/pre-push` is the only git hook. It guards names. `scripts/install_git_hooks.sh` refuses to sit beside any other hook, and the hook lives in the host's shared hooks folder: a cloud clone has none.
- `.claude/settings.json` has one PreToolUse hook (`block-shared-tree-git.sh`). It is in the repo, so it travels to any clone that runs Claude Code.

**What of `scripts/affected_tests.py` can be reused.**
- Yes: `changed_files(repo, base)` (line 543): commits since the base, uncommitted and untracked files, `--no-renames` (a rename shows both paths). This is the exact input the check needs.
- Yes: `BROAD` (line 64, "files most tests read") as a cross-check on the shared list. In the draft 5 of its 24 rows fall in a part, not in shared (`python3 $D/facts.py | grep BROAD`): 3 are crate files of `rule-packs` (fine), and `crates/codex-ingest/tests/common/operator_samples.rs` and `src/rules_core/rules_catalog/mod.rs`, which should move to shared.
- No: `match()` (line 361). Its rules answer "which tests read this file", by text search. Most need the index and give no owner. So the owner map needs its own table, but no second diff code.

**The split by path works.** Draft map, first match wins (`python3 $D/owner_map.py count`, 8 s; total equals `git ls-files | wc -l` = 254,923; files no rule places: 0):

| Part | Kind | Main rule (glob) | Files |
|---|---|---|---|
| `pf1e-join` | part, one owner | `data/sheet_rules/**`, `data/rules_tables/**`, `data/class_feature_grants/**`, `src/rules_core/rules_catalog/**`, `tests/corpus_catalogs/**` and the small `data/` folders | 79,676 |
| `parked:{system}` (10 parts) | part | `data/pcgen-systems/{system}/**` | 72,138 |
| `pf1e-book:{book}` (179 parts) | part | `data/corpus/{book}/**` | 68,925 |
| `starfinder-1e` | part | `data/starfinder-1e/**`, `**/sf_*`, `*tarfinder*` | 17,918 |
| `records` | always allowed (see 4, card 2) | `docs/stc/**`, `docs/retro/**`, `docs/release/**`, `archived-tests/**`, `artifacts/**` | 12,551 |
| `pf1e-screens` | part | rest of `apps/desktop/src/**` and `apps/desktop/src-tauri/src/**` | 960 |
| `pf1e-engine` | part | rest of `src/rules_core/**`, `tests/**`, `scripts/oracle_harness/**` | 936 |
| `app-shell` | shared | `main.rs`, `rule_system_adapter.rs`, print frame, `src/rules_core/sheet_rule*.rs`, `src/saved_character/**`, settings, update, feedback, ui-smoke | 602 |
| `tools` | shared | `scripts/**`, `tools/**`, `.github/**`, `docs/architecture/**`, root files | 340 |
| `converter` | shared | `crates/codex-ingest/**` less the two parts below; book, ingest, derive, census scripts | 336 |
| `pf1e-import` | part | `crates/codex-ingest/src/pcg_import/**`, `tests/fixtures/pcg_characters/**`, parity harness | 215 |
| `rule-packs` | part | `crates/codex-pack/**`, `crates/formula-sheet/**`, `docs/packs/**`, `**/packs/**` | 125 |
| `third-builtin` | part | `data/*-red/**`, `src/rules_core/<t3>/**`, `**/<t3>_*`, its screens | 110 |
| `campaigns` | part | `src/campaign/**`, `apps/desktop/src/campaign/**`, `apps/desktop/src/dmToolkit/**` | 74 |
| `pf1e-print` | part | `apps/desktop/src-tauri/src/print/**` less the frame and other systems | 17 |

"0 files with no rule" is weak on its own: 1,546 files are placed only by a catch-all rule such as `tests/**` (last line of `python3 $D/replay.py`; of them `tests/**` 756, `apps/desktop/src/**` 362, `scripts/**` 241, `src/rules_core/**` 138). A catch-all says "not claimed by another part", not "proven Pathfinder".

**The map replayed on real work.** 1,091 commits since 2026-12-01 (no merges) changed a file outside `records` (`python3 $D/replay.py`, run from `$D`):
- 546 of 1,091 touch exactly one part. If the four list files (two test inventories, `spec.json`, the ui-smoke inventory) no longer count, 643 touch one part or none (43 none, 600 one).
- 244 more touch shared files only. 400 touch one part and nothing shared.
- 563 of 1,091 touch a shared part. Shared code, not the data, is what blocks parallel sessions.
- Most frequent pairs (commits that touch both): engine and screens 126; converter and join 120; converter and engine 106; engine and join 91; shell and screens 91.
- With converter, join and books as one line: 681 of 1,091 touch one line or none (43 none, 638 one) (`python3 $D/replay2.py`).
This counts commits, not conflicts, and the old sessions did not try to stay in a part.

**Test files per part** (the map over `docs/testing/test-inventory.tsv`; `replay.py`, line "test files per part"): engine 543, converter 214, screens 182, tools 141, join 140, shell 107, campaigns 32, Starfinder 30, third built-in 26, packs 23, import 22, print 4, records 1. This answers one "not found out" item of the intake by path; a test of one system that lives in a shared file counts for the shared part.

**`_vars` cannot be split per book by file name.** 2,817 of 7,734 files in `data/sheet_rules/_vars` hold rules from more than one book (`python3 $D/facts.py`, first line). `_tokens.json` (20 MB, one file) has a `book` per entry, so it can be split. The converter has no book option (`grep -n -i book crates/codex-ingest/src/bin/sheet_rule_convert.rs` shows a system option only). So books in parallel, then one join owner: this stays.

**`character_hub.rs`.** 29,165 lines (`wc -l apps/desktop/src-tauri/src/character_hub.rs`); 115 commits since 2026-12-01 without merges (`git log --since=2026-12-01 --no-merges --format=%h -- apps/desktop/src-tauri/src/character_hub.rs | wc -l`). 17,020 of the lines are one test module, lines 10,711 to 27,730 (`awk 'NR>=10711&&NR<27731' <file> | wc -l`). It holds 70 commands (`grep -c '#\[tauri::command'`). In the first 10,710 lines, comments left out, only 14 lines name a game system or another system's module (`awk 'NR<10711&&!/^ *\/\//' <file> | grep -cE 'GameSystem::|sf_[a-z]+::|<t3>_[a-z]+::|<t3>::|STARFINDER'`). So it is a Pathfinder file with a few branches, not a knot of three systems.

**The engine.** Apart from game system folders and the catalog, `src/rules_core` is 194,777 lines (`git ls-files src/rules_core | grep '\.rs$' | grep -vE 'rules_catalog|/<t3>/|/sf_|game_system' | xargs cat | wc -l`). Starfinder's own engine files are 3,758 lines, the third system's 9,841, the two pack crates 4,008 (`git ls-files <folder> | xargs wc -l`; inline tests are in the figures, `crates/*/tests` are not). 10 engine files outside the system folders name a system (`grep -rlE 'GameSystem::|sf_[a-z]+::|<t3>::' src/rules_core --include=*.rs | grep -vE '/<t3>/|/sf_'`).

**PR check.** `.github/workflows/pr-tests.yml`: the job `changes` runs always, also for docs, and the summary job `report` (check name "Test (PR into develop)") fails when it fails. So a step there is enough. Two traps: (a) that checkout has depth 1, so there is no base to diff; (b) the file list from the GitHub API stops at 3,000 files, and a book change can hold more. `fetch-depth: 2` and `git diff HEAD^1 HEAD` solves both.
GitHub itself does not enforce the check: the `develop` ruleset holds deletion, non_fast_forward, copilot_code_review, pull_request and no required status check (`gh api repos/electricm0nk/codex/rulesets/18250851 --jq '[.rules[].type]'`). `scripts/merge_pr.sh:34` reads the check rows.
The last full run took 49 min (run 52883335422); three system branches took 2 h 11 min to 2 h 37 min (`gh run list --workflow pr-tests.yml --limit 8 --json databaseId,startedAt,updatedAt,headBranch`). Every session with its own pull request pays this.

## 2. Cause

- Parts collide because: (1) three lists grow in one file each; (2) converter and shell code serve all systems; (3) the trees made by the join are whole-tree output; (4) tests sit inside the largest source file.
- No session is stopped because the scope lives only in the prompt text (STC-50 `workflow-instruction.md` §3, "Write scope"; the lane runs a `git diff --name-only` and reads it by eye, §4).

### Shared files and what to do

Commit counts: `replay.py`, the list at its end; for files of a part: `git log --since=2026-12-01 --name-only --no-merges --pretty=format: | sort | uniq -c | sort -rn`.

| File | Commits | What to do |
|---|---|---|
| `docs/testing/test-inventory.md` | 215 | Generate, stop tracking. Nothing but people reads it; `test_inventory.py check` compares it |
| `docs/testing/test-inventory.tsv` | 205 | Split by part (rows are one line each). Cheaper first step: `merge=union` in `.gitattributes`; `check` already catches a double row. Not checked: whether GitHub's own merge honours `union` |
| `apps/desktop/src-tauri/src/character_hub.rs` | 115 | Split: first the test module out (STC-52), then commands by topic (STC-53) |
| `src/rules_core/sheet_rule.rs` (5,942 lines) | 72 | One owner (`app-shell`). Split later with the engine plan |
| `apps/desktop/scripts/ui-smoke/spec.json` | 65 | Split into one file per screen group; 326 rows, 216 of them screen `sheet`, so split `sheet` by tab as well |
| `docs/testing/ui-smoke-inventory.md` | 59 | Generate, stop tracking |
| `tests/fixtures/pcg_characters/difference-count.txt` | 59 | One owner (`pf1e-import`) |
| `crates/codex-ingest/src/pcgen_import/sheet_rule/*.rs` | 50, 41, 36 for the top three | One owner (`converter`) |
| `data/token_mapping/token-coverage.json` | 30 | Generate at the join only |
| `scripts/slow-tier.tsv` | 26 | One row per test: same treatment as the test inventory |
| `src/rules_core/rules_catalog/golden_digests.txt` | 32 | Generate at the join only |
| Hand lists per book: `BOOK_INPUTS` (`gen_equipment_gap_tables.rs:581`, `gen_feat_gap_tables.rs`), `BOOK_SPECS` (`cache_gen/feat_gap.rs`), `BOOK_SOURCES` (`ingest_race_traits.rs:216`), `RACE_CORPUS_BOOKS` (`race_resolver.rs:554`), `hand_authored_feat_tables` (`feats_all.rs:165`), `HAND_CODES` (`scripts/book_registry.py:203`), `docs/governance/license-matrix.md` | not listed | Move the plain lists into `book.json` and let `scripts/book_registry.py` write them, as it does for its other lists. Until then: join owner only |
| `apps/desktop/src-tauri/src/main.rs` | 20 | One owner (`app-shell`); a part asks for its registration line |
| Pinned totals in tests (`scripts/book_counts.py` `PINS`, line 62 on) | not counted | Join only |
| `Cargo.toml`, `Cargo.lock`, `scripts/verify.sh`, `.github/**`, `AGENTS.md` | `verify.sh` 21 | One owner (`tools`) |

## 3. Every place a fix must reach

- **The check:** new `scripts/owner_map.py`, `scripts/owner-map.toml`, `scripts/tests/test_owner_map.py`; import `changed_files` from `affected_tests.py`; a step in the `changes` job of `pr-tests.yml` plus `scripts/tests/test_pr_tests_workflow.py` (it runs the shell of that job); a `tools` row in `docs/testing/test-inventory.tsv` and a render; a line in AGENTS.md "If you are dispatching work to other agents"; `docs/architecture/testing.md`; the dispatch prefix in the STC-52 `workflow-instruction.md` and in `docs/governance/workflow-instruction-template.md`. Python script tests run in no gate today (CODEX-178), so the PR step must run `test_owner_map.py` itself.
- **Inventories not tracked:** readers of the name `test-inventory` outside packages: `pr-tests.yml`, AGENTS.md, `getting-started.md`, `testing.md`, `receipt_return_check.py`, `test_inventory.py`, `verify.sh`, `test_affected_tests.py` (line 323 reads the .tsv), `test_test_inventory.py` (`git grep -l test-inventory -- ':!docs/stc' ':!docs/retro' ':!archived-tests'`).
- **`spec.json` split:** `run.mjs`, `render-inventory.mjs`, `lib/resultsSkeleton.mjs`, `lib/rowSelection.mjs` and its tests, `uiSmokeProbe.test.ts`, `uiSmokeSpecSchema.test.ts`, `scripts/book_counts.py`, `scripts/verify-baselines.env`, `scripts/tests/test_files_you_own.py`, `tests/source_audits/shipping_source_has_no_stubs_audit.rs`, `scripts/files_you_own.py` (category "ui-smoke"). Same grep with `spec\.json`. Some hits may only mention the name.
- **`character_hub.rs` tests out:** `apps/desktop/src-tauri/tests/old_save_loads_unchanged.rs:21` includes the file by `#[path]`, so use `#[cfg(test)] #[path = "character_hub_tests.rs"] mod tests;` (the file's own pattern at lines 29,123 on) and keep the new file in `src/`. Then `character_hub::tests::...` names stay, and so do the 72 slow-tier rows that hold them (`grep -c 'character_hub::tests' scripts/slow-tier.tsv`). `book_counts.py` lines 70 and 72 pin regexes to the old file. Line 10,721 reads the file's own source with `include_str!`; check what it searches for. The test inventory needs a new row. `tests/commands_off_main_thread.rs`, `packaged_resources.rs`, `every_character_root_writer_mirrors.rs` read the production part: no change expected.

## 4. Proposed work cards

Tests come from `python3 scripts/affected_tests.py <files>`. It picked for cards 1 to 3: `python3 -m unittest scripts/tests/test_affected_tests.py test_pr_tests_workflow.py test_receipt_return_check.py test_test_inventory.py` (paths shortened) and `verify.sh --local --only test-inventory`; `.gitattributes` has no rule and would widen to `cargo test --workspace`, which AGENTS.md rule 10 would not justify: state that in the receipt.

**Card 1. Owner map and `owner_map.py`** (small to medium: the draft works, about 50 lines; the time goes into reading the rules).
- Format: one checked-in TOML file (Python's `tomllib`, already used by `affected_tests.py`). A list of `[[part]]` with `name`, `kind` (`part`, `shared`, `record`), `owns` (globs), and for shared a `handling` word (`generate`, `split`, `one-owner`). First match wins. `{x}` in a glob is one path segment and gives parts such as `pf1e-book:ultimate_magic`, so a new book needs no edit.
- Commands: `place <file>...`, `count`, `validate`, `check`.
- Done when: `validate` exits 1 on a tracked file with no rule, a glob that matches nothing, and a `BROAD` file in a part without a written exception; exits 0 on the tree; the unit test plants one case of each. Add a listing of files placed by a catch-all only, so a new file of another system is seen.
- Owns: the three new files, its inventory row. Must not touch: any code. Runs beside everything except other cards that add a test (inventory).

**Card 2. The write-scope check** (small; after card 1).
- Input: part names and a diff. `python3 scripts/owner_map.py check --part starfinder-1e --base origin/develop`. It reads commits, uncommitted and untracked files (`changed_files`). Exit 0 inside; 1 and one line per file outside with its owner; 2 bad input or unknown part.
- Always allowed: the session's own package folder (`--package docs/stc/stc-NN-...`) and its own `docs/retro/events/<name>.jsonl`. NOT all of `docs/stc/**` as the draft does.
- The map is read from the base commit (`git show <base>:scripts/owner-map.toml`), so a session cannot widen its own part. First use: the base has no map, then fall back to the tree and say so.
- Where it runs: (1) the dispatch prefix: before the first commit and before each push; (2) the PR check, job `changes`, which reads a line `Write-scope: <parts>` from the pull request body live (`gh api`, so a re-run sees an edit), with `fetch-depth: 2` and base `HEAD^1`. A line `Write-scope: lead <reason>` passes for a join or a package pull request. No line: the check fails and says what to add. The body is untrusted text: pass it by environment variable, never inside the script text.
- Not a git hook now: a cloud clone has none, and a host hook shares one slot with the name guard. Build it only if a session pushes outside its part anyway.
- Done when: a planted diff with one foreign file exits 1 and names it; a rename out of a foreign part exits 1; the same diff inside exits 0; the workflow test covers no line, a wrong part, and `lead`.
- Owns: `owner_map.py`, its test, `pr-tests.yml`, `test_pr_tests_workflow.py`, the AGENTS.md lines, `testing.md`. Collides with any card that edits `pr-tests.yml` (CODEX-178).

**Card 3. Lists that every session edits** (medium: three lists, several readers). Inventories: stop tracking the two generated pages, split or union-merge the .tsv; split `spec.json`. Done when: in a throwaway clone two branches that each add a test row and a smoke row merge with no conflict, and `test_inventory.py check` passes. Split it in two if time is short: 3a inventory, 3b `spec.json`. 3a collides with every card that adds a test, so run it first or last, alone. 3b collides with P1 to P5 cards that add a smoke row.

**Card 4. `character_hub.rs`: tests to their own file** (small edit, large proof: 654 `#[test]` lines in the file by `grep -c '^    #\[test\]'`, and 212 slow tests left to the PR check by the picker). Move only, no other change. Done when: the list of test names is the same before and after (`cargo test ... -- --list`, diff empty) and the file is under about 12,200 lines. Collides with every P card that touches this file: do it after the P fixes or leave it to the first hour of STC-53. If Sunday is at risk, drop this first.

**Card 5. The split plan document** (medium; docs only; one owner). In the package folder, and the parts page in `docs/architecture/parts.md` for a fresh session: what a part is, the table from section 1, how to start, which checks to run, who owns shared files, how work comes together. Done when: every part has an owner rule, a check command that runs without the host, and a start text; `check_doc_links.py` passes. Runs beside code cards.
  The plan must decide:
  1. Lines for the first day of STC-53. My proposal from the replay: (a) Pathfinder data line (converter, join, its books as sub-sessions that write only `data/corpus/{book}`), (b) Pathfinder engine, (c) Pathfinder screens and print, (d) PCGen import, (e) rule packs and the one language, (f) Starfinder, (g) one shell and tools owner. Parked systems: one each, records only, as no engine reads them.
  2. Engine and screens as one or two lines (126 commits touched both).
  3. How a part asks for a shared change: a request to the shell or tools owner, or a small pull request first.
  4. How work comes together: see question 1 below.
  5. The order of the folder move (`docs/stc/stc-46-rule-packs/forward-scope-register.md` L-2) against the map. A glob map makes the move not needed for parallel work; moving about 147,000 Pathfinder files (`git ls-files data/corpus data/sheet_rules | wc -l` prints 146,796) conflicts with every open data branch, so do it between runs or not at all.

**Card 6. The design for ruling 6** (medium; docs only; after the count of ruling 7). Pack sameness level 2, level 3 and the engine split as one design. It must decide:
  1. *The neutral sheet result.* `RuleSystemAdapter` (`apps/desktop/src-tauri/src/rule_system_adapter.rs`) is the seam, but its types are Pathfinder's: `CharacterInput`, `PilotBaseChassisComputation`, `LevelUpPlan`. The third system returns zeros for the first (`<t3>_adapter.rs:468`) and two of three systems return an empty plan (`sf_adapter.rs:538`, `<t3>_adapter.rs:489`). A pack would do the same. Which fields are common: rows with id, label, value, parts (the pack engine's `Row`) and diagnostics?
  2. *The save.* One store or one list over two stores. Today `pack-characters/<id>.json`, schema 1, against the characters root with its envelope and side files (bio, money, portrait, sets). Migration, and what an older app does with a new save.
  3. *The commands.* Which of the 19 pack commands (`docs/architecture/rule-packs.md`, "Commands") become the core command behind the adapter.
  4. *Campaigns.* `campaign_folder.rs:886` reads only the characters root (`pack-differences.md` row 13). The backup format of `src/campaign` is not read by anyone yet.
  5. *Screens and print.* One build screen, sheet view and print path, drawn from the pack's layout, or one frame with a plug per system (`pack-differences.md` rows 8 to 11).
  6. *The language.* Result of ruling 7. A pack never holds a program (the lead's rule).
  7. *Row 5.9:* do the two other built-in systems count as packs.
  8. *The order of build cards, and which line owns each.* Nearly all sit in `app-shell`: one line does them, early, or they block the others.
  Facts to collect: a field table of the two save formats; a list of adapter methods against what each of the four systems really does; for each of the 13 rows of `pack-differences.md`, the target state; the list of rules the pack language cannot say. Done when each of the 13 rows has a target, an order and an owner.

**Card 7. Cloud start, proven once** (medium; needs a real cloud run, which this scout did not do). Small fixes named in section 7, then one fresh cloud session works from `docs/architecture/parts.md` alone: it builds, runs its part's checks, pushes a branch and passes the scope check. Files: `scripts/pcgen-oracle-pin.env`, `.cargo/config.toml` or a setup script, `getting-started.md`. `.cargo/config.toml` is FULL for the picker (whole set), so prefer a setup script that installs `mold` or sets `RUSTFLAGS`.

Order: 1, 2, then 3a alone; 5 and 7 beside them; 6 after the count; 4 last. Cards 1, 2, 5 are the minimum that ruling 1 asks for.

## 5. Questions only the operator can answer

1. **How do sessions deliver in STC-53?** (a) Each session opens its own pull request into `develop`; the check takes 49 min to 2.6 h each. (b) Each session pushes a branch; one join session brings them together daily with one pull request. (c) Code parts own pull request, data parts through the join. *My pick: (c).* It bends the STC-50 lesson "one pull request per package" (intake row 5.15).
2. **Should GitHub itself refuse a merge when the check is red?** Today no rule does. (a) You add "Test (PR into develop)" as a required check in the repo settings. (b) Leave it to `merge_pr.sh`. *My pick: (a)*: with many sessions, a rule is safer than a habit.
3. **Does one session own all shared code (shell, converter, tools)?** (a) Yes, one owner line for shell and tools, and the converter with the Pathfinder data line. (b) Each part may change shared code in a small separate pull request. *My pick: (a).*

## 6. Does not cover

- No build, no test, no cloud run, no trial merge. That a part builds alone in the cloud is NOT shown. All code still compiles as one workspace: the map separates writing, not building or test cost. A book session's file change still selects 154 test files by the picker (`python3 scripts/affected_tests.py data/corpus/people_of_the_sands/book.json`, first line).
- Rules were read from names and folders. I did not open each of the 1,546 catch-all files. Some will have a better owner.
- Inside `pf1e-screens` there is no proven finer cut. `character_hub.rs` is in it.
- Whether GitHub honours `merge=union`; how many cloud runs or PR checks can run at once; whether cloud runs draw on the same quota.
- The hand lists were located, not checked for the facts each row needs in `book.json`.
- The map is about writes. A part that changes a function others call can still break them; only the PR check shows that.
- Draft check tried on this branch only: part `starfinder-1e` exits 1 and names the 4 docs files of the branch; part `records` exits 0 (`python3 $D/owner_map.py check <part> origin/develop`).

## 7. What a cloud session lacks today (listed, not fixed)

Source: `docs/stc/stc-50-system-lanes-handoff.md` (a real cloud run on 2026-12-23 pushed a branch about 6 min after its start) and the files named.

| Host-bound thing | Where | In the cloud |
|---|---|---|
| PCGen checkout | `$PCGEN_REPO_DIR`, `$PCGEN_CORPUS_ROOT`; `scripts/fetch-pcgen-oracle.sh` | The script fetches it, as the PR check does. **Gap:** the fetch is partial (`PCGEN_ORACLE_SPARSE_PATHS` in the pin file) and holds Pathfinder, Starfinder, `_universal`, two game modes, PCG files and one other folder. Not `35e`, `3e`, `modern` or the other parked systems. The old run used the full PCGen repo as a second source |
| `mold` linker | `.cargo/config.toml`, last lines | Missing; the build fails until `RUSTFLAGS="-C link-arg=-fuse-ld=lld"` or an install. `test-image/tools.sh` installs all tools on a fresh Ubuntu and could be the setup script |
| Desktop libraries (webkit and others), Rust and Node versions | `test-image/tools.sh`, `versions.env` | Must be installed for any desktop test |
| Test guests and broker | `scripts/run_tests.sh`; `~/.config/codex/test-guests.env` | No config file means no guest: the script runs locally by design. Wide runs exit 77 unless a reason or `CI=true` |
| Cargo limit (3 processes) | `scripts/compile-cache.sh`, `$HOME/.cache/codex-cargo-slot.lock`; `jobs = 6` in `.cargo/config.toml` | Works alone; counts only its own machine. `jobs = 6` may be wrong for a small box |
| `sccache` cache | `compile-cache.sh` | Empty: first build is cold. STC-51 saw a cold desktop build pass the 900 s launch limit (intake, second refresh) |
| `book_lane_data` binary | `$HOME/cargo-target/stc50-lane-tool/bin` (`scripts/book_lane.py:858`) | Must be built; the run of 2026-12-23 took 114 s |
| Vault | guest reset in `run_tests.sh`; the YouTrack key | Not reachable. A cloud session cannot move cards; the lead does it from receipts |
| Operator samples | `$HOME/workspace/outbox/codex/samples/` | Not there; such tests skip. The import line needs the host, or agreed fixtures |
| Pack A secrets | `PACK_A_REPO`, `PACK_A_TOKEN` | Only in the GitHub workflow. It runs in the PR check |
| Name-guard push hook | `scripts/install_git_hooks.sh` | Not in a fresh clone; the session must install it or run `name_term_guard.py` before a push |
| Global skills, memory, operator CLAUDE.md | home folder of the host | Not there. All rules a session needs must be in the repo |
| Size | `.git` packs 518 MiB (`git count-objects -vH`), `data` 1.1 GB (`du -sh data`); a full sweep needs about 24 GB (AGENTS.md) | Free disk in the cloud: not checked |
