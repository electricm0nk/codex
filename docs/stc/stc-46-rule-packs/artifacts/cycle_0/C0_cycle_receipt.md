# Cycle C0 — cycle_0 / Launch: pre-launch list, placeholder gate, the run script

- **Card ID:** C0   **Model:** fable (the lead; not dispatched)   **RETRO_ACTOR:** stc46-lead
- **Commit SHA(s):** this commit (the SHA is in the kanban row, written by the next commit)   **Base SHA:** 2df19af84b   **Lane / tree:** lead / `.worktrees/tranche-46`
- **Files touched:** `artifacts/cycle_0/{gen_workflow.py,workflow.template.js,workflow.js,dry_run.mjs,red_checks.tsv,run_reds.py,reds.json,C0_cycle_receipt.md}`; `README.md`, `scope-draft.md`, `progress.md`, `risks-and-open-questions.md`, `technical-requirements.md`, `workflow-instruction.md`, `epic-breakdown.md`, `kanban.md` (row C0); `docs/retro/events/stc46-lead.jsonl`
- **FILES YOU OWN closure check:** package files and one retro event file only. Nothing under `apps/`, `src/`, `crates/`, `scripts/`, `tests/`, `tools/`, `data/`, `.github/`, `docs/packs/` (`git show --stat HEAD -- apps src crates scripts tests tools data .github docs/packs` prints nothing).
- **Acceptance criterion (verbatim from epic-breakdown.md):** the §1 outputs pasted in `artifacts/cycle_0/C0_cycle_receipt.md`; the §9 grep returns only (a)/(b) tokens.
- **RED (pre-change command, exit code, failing line quoted):** `python3 -I docs/stc/stc-46-rule-packs/artifacts/cycle_0/gen_workflow.py` → exit 2, the file did not exist at 2df19af84b (`git ls-tree 2df19af84b docs/stc/stc-46-rule-packs/artifacts/` lists `README.md` only). Second RED, found on the way: the first run of the generator → exit 1, `cards with no epic-breakdown section: ['E7.1', 'E7.2', 'E7.3', 'E7.4', 'E7.5']`.
- **GREEN (same command, output):** `wrote docs/stc/stc-46-rule-packs/artifacts/cycle_0/workflow.js: 51 cards (sections only; the rows are read from the board at run time), 22 REDs`; `awk '/agent\(/ && !/model:/' docs/stc/stc-46-rule-packs/artifacts/cycle_0/workflow.js` prints nothing.
- **Figures:**
  - 51 — board rows — `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'` — this package's `kanban.md`.
  - 22 RED checks run, 0 of 22 exited 0 — `python3 -I docs/stc/stc-46-rule-packs/artifacts/cycle_0/run_reds.py` — the 22 dispatched cards of Run 0 and Run A (23 rows less C0). Runs B, C, D (28 rows) have no RED yet.
  - 71 — placeholder-gate lines — `grep -rn '<[a-z_ -]*>' docs/stc/stc-46-rule-packs/ --include=*.md | awk 'END{print NR}'` — the package's `.md` files, before this receipt was written. 50 distinct tokens, 0 of 50 in class (c) (table below).
  - 42 kinds / 1,620 records — Pack A at its `main` `4004b2d` — `python3 -c "import json;m=json.load(open('src/MANIFEST.json'));print(len(m['kinds']),sum(m['kinds'].values()))"` in `$CODEX_PACK_A_DIR`.
- **Row-count command output:** `wrote ... workflow.js: 51 cards`
- **Tests added, with their inventory rows:** none. The script's check is `dry_run.mjs` (a dry run, not a test file).
- **Saved-shape check:** n/a (no saved file changes)
- **Names and content:** no guarded word, no book content, no key, no Pack A path in this receipt or the commit. The Pack A path is read at run time from `~/.config/codex/pack_a_dir`.
- **Build scope verified:** scripts only, on this box (`local:` no cargo, no test suite). `node docs/stc/stc-46-rule-packs/artifacts/cycle_0/dry_run.mjs` → exit 0: `PASS: E0.99 (added after generation) was dispatched`, `PASS: a partial card holds its dependants back`. The stand-in `agent()` throws on a call without a model; none threw.
- **Identifier audit:** n/a (no file under src, crates, apps, scripts, tests, tools, data, docs/packs)
- **Wired-integration four-check audit:** n/a (same reason)
- **Read:** every existing path cited by `workflow-instruction.md §3` and `technical-design.md`, on the pushed branch (output below).
- **Movement, four buckets:** closure 1 (C0) / reclassification 0 / reachability 0 / measurement-correction 1 (the E7 sections)
- **Rulings and defaults applied:** the operator's replies of 2026-12-06 (`progress.md ## Operator replies`): P-10 accepted; Q-7 yes; Q-3 to Q-6 defaults; Q-1 and Q-2 open, they hold E4.1 and E6.5, not launch; the three leftover worktrees are named exceptions. **Lead's choices:** (1) a `partial` or `declined` card is dispatched again inside the run, up to 2 more times, by a new agent (STC-45's rule, copied); (2) the lead's RED is a cheap presence check, the agent runs the full acceptance command first; (3) a `cargo: all` card takes a test-guest slot when one is free (STC-45's rule, copied); (4) E0.1's hash list goes to the agent in the run's `notes` argument, hashes only; (5) the prefix gained the line that reads the Pack A path at run time.
- **Package fixes in this commit:** `epic-breakdown.md` gave E7.1 to E7.5 one shared paragraph; each now has its own section (the generator refused the board without them). `workflow-instruction.md` §2.1 gained the `CODEX_PACK_A_DIR` line; §0 names publish run 177; §4 records the C0 re-read (no path was wrong). `progress.md` and `risks-and-open-questions.md`: Q-1 and Q-2 hold E4.1 and E6.5, not launch. Status lines of `README.md`, `scope-draft.md`, `technical-requirements.md` (P-2, P-4, P-10, P-11).
- **Does not cover:** the dry run uses a stand-in `agent()`: it proves the script parses, a row added later is dispatched, a `partial` card holds its dependants, and every call has a model; it does not prove a real agent obeys the prefix. The 22 REDs are presence checks, not the cards' acceptance commands (0 of 22 is the full command). 28 of 51 rows (Runs B, C, D) have no RED. The path re-read checks that 33 cited files exist and 4 cited lines hold; it does not re-read every sentence of `technical-design.md` against the code. `graphify` was not run; the graph file is dated 2026-12-03, before the STC-45 merge.
- **Status:** complete
- **Remainder:** n/a
- **Retro events emitted:** 1 correction (the E7 sections)
- **Discovered cards:** none
- **Next-cycle plan:** start Run 0 (`runTag: r0`): C1, E0.1, E2.1, E0.4, E0.3, E0.MC, with E0.2 beside it.

## Named exceptions (§1 item 9, operator 2026-12-06)

`stc-46-intake`, `stc45-main` and `tranche-45` are known leftover worktrees. STC-45 is merged. They are not removed.

## Pre-launch checklist output (`workflow-instruction.md §1`)

```text
## 1
KANBAN_OK
## 2 (git fetch origin && git rebase origin/develop && git push -u origin tranche-46)
Current branch tranche-46 is up to date.
 * [new branch]            tranche-46 -> tranche-46
git log --oneline origin/develop -1  -> d1b09d89f4 Merge pull request #437 from electricm0nk/tranche-45   (P-1 met)
git rev-list --count HEAD..origin/develop -> 0 ; git rev-list --count origin/develop..HEAD -> 17
git ls-remote --heads origin tranche-46 | awk 'END{print NR}' -> 1   (P-2 met)
git rev-list --reverse origin/develop..HEAD | head -1 -> d26fa379aae37546fba73930a579ee6b7b91dacb   (<base>)
## 3
github.com
  ✓ Logged in to github.com account (the operator's) (/home/ubuntu/.config/gh/hosts.yml)
  - Active account: true
  - Git operations protocol: https
## 4
0
/home/ubuntu/workspace/repos/codex/.worktrees/tranche-46
## 5
ok
## 6 P-3 (test -d "$CODEX_PACK_A_DIR/src" && git -C "$CODEX_PACK_A_DIR" status --porcelain | awk 'END{print NR}')
0
P-4, P-5, P-6: open (not given). They hold E4.1 and E6.5, not launch.
## 7 P-11
4 15 GiB  (port 2222)
4 15 GiB  (port 2223)
RUN_TESTS_OK
## 8
/dev/sda1       1.5T  317G  1.2T  22% /
## 9
/home/ubuntu/workspace/repos/codex                           dbf1b52b66 [develop]
/home/ubuntu/workspace/repos/codex/.worktrees/release-check  aac8273fdf (detached HEAD)
/home/ubuntu/workspace/repos/codex/.worktrees/stc-46-intake  fa74d9da6b [stc-46-intake]   <- named exception
/home/ubuntu/workspace/repos/codex/.worktrees/stc45-main     40eb56517f [stc45/main]      <- named exception
/home/ubuntu/workspace/repos/codex/.worktrees/tranche-45     8cf3fb6f43 [tranche-45]      <- named exception
/home/ubuntu/workspace/repos/codex/.worktrees/tranche-46     2df19af84b [tranche-46]
## 10
P-10: accepted by the operator, 2026-12-06
## 11 (git ls-remote --heads origin tranche-47 | awk 'END{print NR}')
0     (no tranche-47 branch: the fence check does not apply yet)
## P-12
-rw-rw-r-- 1 ubuntu ubuntu 83109747 Dec  3 09:36 /home/ubuntu/workspace/repos/codex/graphify-out/graph.json
## P-13
yes (the lead has the list; 8 hashes go to E0.1, no word)
```

## §4 re-read on the pushed branch (`for f in ...; do test -e $f; done`, then `sed`/`grep -n`)

33 of 33 cited existing paths are present: `src/rules_core/game_system.rs`, `apps/desktop/src-tauri/src/rule_system_adapter.rs`, `apps/desktop/src-tauri/src/print/{model.rs,mod.rs}`, `apps/desktop/src-tauri/resources/print/frame.typ`, `apps/desktop/src/characterHub/LandingScreen.tsx`, `src/saved_character/mod.rs`, `apps/desktop/src-tauri/src/main.rs`, `apps/desktop/src-tauri/{Cargo.toml,tauri.conf.json}`, `apps/desktop/package.json`, `apps/desktop/scripts/ui-smoke/{spec.json,render-inventory.mjs}`, `scripts/{verify.sh,verify-baselines.env,files_you_own.py,wait_for.py,compile-cache.sh,package_name_guard.py,package_name_guard_baseline.json,test_inventory.py,retro.py,run_tests.sh}`, `.github/workflows/{pr-tests.yml,publish-tester-release.yml}`, `apps/desktop/src/release/buildVersionTriple.test.ts`, `apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts`, `docs/stc/current-release.json`, `tools/release/resolve_release_notes.py`, `docs/testing/test-inventory.tsv`, `docs/retro/schema.json`, `README.md`, `docs/stc/stc-47-intake.md`.

```text
LandingScreen.tsx:14                 -> export type RuleSetId = ...            (holds)
print/model.rs:35                    -> pub const GRID_COLUMNS: u8 = 12;       (holds)
print/model.rs:28                    -> pub struct SheetDocument {             (holds)
saved_character/mod.rs:36            -> pub game_system: String,               (holds)
game_system.rs:19                    -> pub enum GameSystem {
rule_system_adapter.rs:72            -> pub trait RuleSystemAdapter {
Cargo.toml:2                         -> members = ["crates/*"]
src-tauri/Cargo.toml:22              -> ureq = { version = "2", ... }
apps/desktop/package.json:19         -> "@tauri-apps/plugin-dialog": "^2.7.2"
main.rs:264                          -> .invoke_handler(tauri::generate_handler![
verify.sh:1887                       -> run_ingest_full() {
ls crates                            -> codex-ingest      (codex-pack and formula-sheet are new)
ls docs/packs                        -> No such file      (new)
node -p version                      -> 0.45.0            (C1's RED)
gh run list -w publish-tester-release.yml -L 1 -> number 177, develop, in progress
```

## §9 placeholder gate (`grep -rn '<[a-z_ -]*>' docs/stc/stc-46-rule-packs/ --include=*.md`)

71 lines. Every token is class (a) or (b); class (c): 0. Count per token (`grep -o '<[a-z_ -]*>' | sort | uniq -c`; this box's `grep -o` on a 71-line file, checked against the list of §9 by eye):

```text
     12 <card-id>
      8 <lane>
      8 <epic>
      7 <run>
      6 <text>
      6 <pack_id>
      5 <sha>
      4 <folder>
      4 <card>
      3 <version>
      3 <name>
      3 <n>
      3 <list>
      3 <file-or-src-dir>
      3 <base>
      2 <your tree>
      2 <what was run and read>
      2 <what is wrong>
      2 <value>
      2 <type>
      2 <the symbols or paths your card names>
      2 <the exact command>
      2 <system>
      2 <symbol>
      2 <scope>
      2 <run id>
      2 <record name>
      2 <reason>
      2 <pidfile>
      2 <paths>
      2 <path>
      2 <member>
      2 <log>
      2 <launch date>
      2 <kind>
      2 <how>
      2 <field>
      2 <epic-start>
      2 <crate>
      2 <command>
      2 <cmd>
      2 <book>
      2 <app data>
      1 <word>
      1 <stage>
      1 <repo>
      1 <owner>
      1 <major>
      1 <file>
      1 <build>
```

Class (b): `<run>`, `<base>` (bound by the generator to `d26fa379aae3`; `grep -c "<base>" workflow.js` → 0), `<launch date>` (2026-12-06, in `progress.md ## Run handle`). The rest are class (a).

Full output:

```text
docs/stc/stc-46-rule-packs/receipts.md:24:**Path:** `artifacts/<epic>/<card-id>_cycle_receipt.md`, where `<epic>` is `cycle_0` for C0, C1 and `epic_0` …
docs/stc/stc-46-rule-packs/receipts.md:25:`epic_7` for E0 – E7. Evidence beside it under `artifacts/<epic>/<card-id>/`.
docs/stc/stc-46-rule-packs/receipts.md:30:# Cycle <card-id> — <epic> / <text>
docs/stc/stc-46-rule-packs/receipts.md:32:- **Card ID:** <card-id>   **Model:** opus | sonnet | fable   **RETRO_ACTOR:** stc46-<card-id>
docs/stc/stc-46-rule-packs/receipts.md:33:- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Lane / tree:** <lane> / <path>
docs/stc/stc-46-rule-packs/receipts.md:34:- **Files touched:** <list> (lane `packa`: the Pack A repo's paths, and its branch and SHA)
docs/stc/stc-46-rule-packs/receipts.md:36:- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
docs/stc/stc-46-rule-packs/receipts.md:37:- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
docs/stc/stc-46-rule-packs/receipts.md:38:- **GREEN (same command, output, `N passed` line):** <text>
docs/stc/stc-46-rule-packs/receipts.md:39:- **Figures:** <value> — <text: predicate and denominator> — <the exact command> — <scope>
docs/stc/stc-46-rule-packs/receipts.md:41:- **Tests added, with their inventory rows:** <paths>
docs/stc/stc-46-rule-packs/receipts.md:44:- **Build scope verified:** the exact command run in each workspace touched, its scope, the log path, the SHA and the host (`guest test-01` / `guest test-02`, or `local: <reason>`); every `test result: FAILED` attributed to its `Running` line by name
docs/stc/stc-46-rule-packs/receipts.md:45:- **Identifier audit:** OK_NO_BUNDLE_TAGS | <list>
docs/stc/stc-46-rule-packs/receipts.md:47:- **Read (screen, print, schema, checker and Pack A cards):** <what was run and read>
docs/stc/stc-46-rule-packs/receipts.md:55:- **Next-cycle plan:** <text>
docs/stc/stc-46-rule-packs/README.md:51:| Target version | `0.46.0`; the publish stamps `0.46.<run>` |
docs/stc/stc-46-rule-packs/README.md:97:`0.46.<run>`, where `<run>` is the GitHub run number of the first publish after E7.5 merges
docs/stc/stc-46-rule-packs/epic-breakdown.md:91:`packs-full` in the full set runs `cargo test --locked -p <name>` for every crate under `crates/` except
docs/stc/stc-46-rule-packs/epic-breakdown.md:104:the `develop` publish to green, and writes `STC-47 MAY CUT FROM develop AT <sha>` in `progress.md`; **no** — it
docs/stc/stc-46-rule-packs/epic-breakdown.md:110:AT <sha>` in `progress.md`; send the operator a push notification: *"STC-46 Run 0 is done. STC-47 can start. Worktree:
docs/stc/stc-46-rule-packs/epic-breakdown.md:188:`codex-pack-check <file-or-src-dir>`; builds a pack from a source folder the way the Pack A build does; install
docs/stc/stc-46-rule-packs/intake.md:80:   (`grep -rli <name> <folder> --include=*.rs --include=*.ts --include=*.tsx | wc -l`; the total is
docs/stc/stc-46-rule-packs/intake.md:81:   `find <folder> -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) | wc -l`):
docs/stc/stc-46-rule-packs/intake.md:119:   (`find $PCGEN_CORPUS_ROOT/<folder> -name '*.lst' | wc -l`, pin `7f818006e3`): `pathfinder` 2,939; `35e` 1,296;
docs/stc/stc-46-rule-packs/intake.md:173:exists: print already goes `layout/<system>.rs` -> `SheetDocument` (`apps/desktop/src-tauri/src/print/model.rs`)
docs/stc/stc-46-rule-packs/intake.md:200:Pathfinder and Starfinder share one engine. Pathfinder data is already one folder per book (`data/corpus/<book>`),
docs/stc/stc-46-rule-packs/decisions.md:98:| D-3 | The pack file stays draft-0's form: a gzip tar named `<pack_id>-<version>.codexpack`, with a SHA-256 list of its members | Pack A already builds it; its v0.1.0 release carries one | one JSON file (images would need base64) |
docs/stc/stc-46-rule-packs/decisions.md:107:| D-12 | The app keeps one file per pack in its data folder: `packs/<pack_id>.codexpack`, plus where it came from | §4.2: newest only | keep old versions |
docs/stc/stc-46-rule-packs/workflow-instruction.md:35:- **First concrete build value:** `0.46.<run>`, `<run>` = the GitHub run number of the first publish after E7.5
docs/stc/stc-46-rule-packs/workflow-instruction.md:77:Every `agent()` prompt starts with this block, byte-identical except the bound values `<card-id>`, `<lane>`,
docs/stc/stc-46-rule-packs/workflow-instruction.md:78:`<run id>`. The lead writes the script with this block to `artifacts/cycle_0/workflow.js` at launch.
docs/stc/stc-46-rule-packs/workflow-instruction.md:83:- export RETRO_ACTOR=stc46-<card-id>
docs/stc/stc-46-rule-packs/workflow-instruction.md:87:- ONE WRITER PER TREE. Your lane's tree is /home/ubuntu/workspace/repos/codex/.worktrees/stc46-<lane>
docs/stc/stc-46-rule-packs/workflow-instruction.md:90:      git -C /home/ubuntu/workspace/repos/codex worktree add -b stc46/<lane> \
docs/stc/stc-46-rule-packs/workflow-instruction.md:91:          /home/ubuntu/workspace/repos/codex/.worktrees/stc46-<lane> origin/tranche-46
docs/stc/stc-46-rule-packs/workflow-instruction.md:92:  Start EVERY command with `cd <your tree> &&`. Never write in /home/ubuntu/workspace/repos/codex itself or in
docs/stc/stc-46-rule-packs/workflow-instruction.md:94:- export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc46-<lane>   # one per lane per source tree; NEVER under
docs/stc/stc-46-rule-packs/workflow-instruction.md:98:- TESTS GO THROUGH THE DOOR: run every test command as `scripts/run_tests.sh -- <command>`; `scripts/verify.sh`
docs/stc/stc-46-rule-packs/workflow-instruction.md:130:      python3 scripts/files_you_own.py <the symbols or paths your card names> \
docs/stc/stc-46-rule-packs/workflow-instruction.md:131:          | tee $PACKAGE/artifacts/<epic>/<card-id>/files_you_own.txt
docs/stc/stc-46-rule-packs/workflow-instruction.md:132:  and `graphify query "<symbol>"` from /home/ubuntu/workspace/repos/codex (read-only). A file you write outside
docs/stc/stc-46-rule-packs/workflow-instruction.md:145:  `nohup <cmd> > <log> 2>&1 & echo $! > <pidfile>` and poll inside this turn.
docs/stc/stc-46-rule-packs/workflow-instruction.md:155:- FIRST COMMAND (wrong-base control; <base> is tranche-46's first commit, bound by C0):
docs/stc/stc-46-rule-packs/workflow-instruction.md:156:  cd /home/ubuntu/workspace/repos/codex/.worktrees/stc46-<lane> && test -d docs && test -d scripts \
docs/stc/stc-46-rule-packs/workflow-instruction.md:159:    && git merge-base --is-ancestor <base> HEAD \
docs/stc/stc-46-rule-packs/workflow-instruction.md:179:`artifacts/<epic>/<card-id>/files_you_own.txt` exists and was written before the card's first commit. The lead
docs/stc/stc-46-rule-packs/workflow-instruction.md:189:`docs/retro/schema.json`; `python3 scripts/retro.py help <type>`. No guarded word in any event.
docs/stc/stc-46-rule-packs/workflow-instruction.md:209:   run with parallel lanes;** start a new run with `START=<card>`.
docs/stc/stc-46-rule-packs/workflow-instruction.md:288:7. **Verify once at the widest scope the change reaches.** A crate change: `cargo test --locked -p <crate>` and
docs/stc/stc-46-rule-packs/workflow-instruction.md:293:8. **Receipt** to `artifacts/<epic>/<card-id>_cycle_receipt.md` (§7). Update the card's `kanban.md` row and append a
docs/stc/stc-46-rule-packs/workflow-instruction.md:330:- **(a) schema or command tokens** a running card binds: `<card-id>`, `<lane>`, `<sha>`, `<n>`, `<epic>`,
docs/stc/stc-46-rule-packs/workflow-instruction.md:331:  `<value>`, `<cmd>`, `<log>`, `<pidfile>`, `<type>`, `<file>`, `<card>`, `<path>`, `<list>`, `<text>`,
docs/stc/stc-46-rule-packs/workflow-instruction.md:332:  `<command>`, `<epic-start>`, `<stage>`, `<major>`, `<build>`, `<run id>`, `<symbol>`, `<crate>`, `<kind>`,
docs/stc/stc-46-rule-packs/workflow-instruction.md:333:  `<pack_id>`, `<version>`, `<member>`, `<record name>`, `<field>`, `<what is wrong>`, `<how>`, `<file-or-src-dir>`,
docs/stc/stc-46-rule-packs/workflow-instruction.md:334:  `<the symbols or paths your card names>`, `<app data>`, `<word>`, `<owner>`, `<repo>`, `<your tree>`,
docs/stc/stc-46-rule-packs/workflow-instruction.md:335:  `<what was run and read>`, `<the exact command>`, `<scope>`, `<reason>`, `<paths>`, and in `intake.md`'s quoted
docs/stc/stc-46-rule-packs/workflow-instruction.md:336:  measures `<name>`, `<folder>`, `<system>`, `<book>`;
docs/stc/stc-46-rule-packs/workflow-instruction.md:337:- **(b) a deferred value with a named resolution point:** `<run>` in `0.46.<run>` → the GitHub run number of the
docs/stc/stc-46-rule-packs/workflow-instruction.md:338:  first publish after E7.5 merges (§0); `<base>` in the prefix → `tranche-46`'s first commit, bound by C0; `<launch date>` in §11 → the date
docs/stc/stc-46-rule-packs/workflow-instruction.md:346:1. `python3 scripts/retro.py summary --since <epic-start> --json`; fold the counts and any key that fired more than
docs/stc/stc-46-rule-packs/workflow-instruction.md:364:2. **Retrospective (E7.1).** `python3 scripts/retro.py summary --since <launch date> --json` → write
docs/stc/stc-46-rule-packs/workflow-instruction.md:379:   `gh pr create --base develop --head tranche-46`; wait inside the turn on `gh pr checks <n> --watch`, under
docs/stc/stc-46-rule-packs/workflow-instruction.md:382:   `tranche-46 → develop` (`gh pr merge <n> --merge`), then watches the `develop` run of
docs/stc/stc-46-rule-packs/workflow-instruction.md:395:| Never resume a parallel script | new run with `START=<card>` | `progress.md ## Run handle` |
docs/stc/stc-46-rule-packs/technical-design.md:33:A gzip tar, `<pack_id>-<version>.codexpack`, as draft-0 builds it today (the Pack A repo's
docs/stc/stc-46-rule-packs/technical-design.md:39:| `<kind>.json` | one JSON array of records per kind |
docs/stc/stc-46-rule-packs/technical-design.md:70:Library: `read(bytes) -> Pack | Errors`, `check(&Pack) -> Report`. Binary: `codex-pack-check <file-or-src-dir>`
docs/stc/stc-46-rule-packs/technical-design.md:86:**Errors** (E2.5): one line each — `<member>:<record name>:<field>: <what is wrong>. Fix: <how>`. All errors are
docs/stc/stc-46-rule-packs/technical-design.md:132:`<app data>/packs/<pack_id>.codexpack` plus `<pack_id>.source.json` (`{kind: file|github, repo?, pulled_at,
docs/stc/stc-46-rule-packs/artifacts/README.md:9:| `epic_1/` … `epic_7/` | each epic's receipts and evidence, under `<card-id>/` |
docs/stc/stc-46-rule-packs/progress.md:32:with parallel lanes is never resumed; a new run starts with `START=<card>`.)
```

## The lead's REDs (`run_reds.py`; also in `progress.md ## Dispatch log`)

| Card | Command | Exit | Line |
|---|---|---|---|
| C1 | `test "$(node -p "require('./apps/desktop/package.json').version")" = 0.46.0` | 1 | (no output: the thing the check looks for is absent) |
| E0.1 | `test -f scripts/name_term_guard.py && grep -q 'name-terms' scripts/verify.sh` | 1 | (no output: the thing the check looks for is absent) |
| E2.1 | `test -f crates/codex-pack/Cargo.toml` | 1 | (no output: the thing the check looks for is absent) |
| E0.4 | `grep -q 'packs-full' scripts/verify.sh && grep -q 'packs-full' .github/workflows/pr-tests.yml` | 1 | (no output: the thing the check looks for is absent) |
| E0.3 | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/baseline.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.MC | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/E0.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.2 | `test -f scripts/pack_shape_census.py && test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/pack_a_shape.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.P | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/run-plan.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.1 | `test -f docs/packs/schema/manifest.schema.json && test -f docs/packs/schema/record.schema.json` | 1 | (no output: the thing the check looks for is absent) |
| E1.2 | `test -f docs/packs/formulas.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.3 | `test -f docs/packs/schema/kinds/creation_step.schema.json && test -f docs/packs/build-steps.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.4 | `test -f docs/packs/schema/layout.schema.json && test -f docs/packs/sheet-layout.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.5 | `test -f docs/packs/example/MANIFEST.json` | 1 | (no output: the thing the check looks for is absent) |
| E1.6 | `test -f docs/packs/README.md && test -f docs/packs/ai-start-here.md && test -f docs/packs/versions.md && test -f docs/packs/safety.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.7 | `grep -qi '^#.*rule packs' README.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.MC | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_1/E1.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E2.2 | `grep -rqs 'fn manifest_' crates/codex-pack` | 2 | (no output: the thing the check looks for is absent) |
| E2.3 | `grep -rqs 'fn records_' crates/codex-pack` | 2 | (no output: the thing the check looks for is absent) |
| E2.4 | `grep -rqs 'fn links_' crates/codex-pack` | 2 | (no output: the thing the check looks for is absent) |
| E2.5 | `grep -rqs 'Fix:' crates/codex-pack/src` | 2 | (no output: the thing the check looks for is absent) |
| E2.6 | `grep -qs 'codex-pack-check' crates/codex-pack/Cargo.toml` | 2 | (no output: the thing the check looks for is absent) |
| E2.MC | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
