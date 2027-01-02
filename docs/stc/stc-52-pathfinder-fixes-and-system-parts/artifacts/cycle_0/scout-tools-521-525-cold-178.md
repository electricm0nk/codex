> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `tools-521-525-cold-178`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# Scout facts: tools and tests (CODEX-521, cold build, CODEX-525, CODEX-178, rows 5.15, 5.8, 5.10)

Read at `6e652fbbff3` (`git rev-parse --short HEAD`) in `<the tranche-52 worktree>` on 2027-01-01. Paths are relative to that tree.
Nothing was built. No test ran. The one tool run was `ruled_rows.py --check` and in-memory calls of its functions.
"Picker" means `python3 scripts/affected_tests.py <files>` (it only prints).

Words used: **door** = `scripts/run_tests.sh` (the wrapper that runs tests here or on a test machine). **Ledger** = a list of
accepted differences between PCGen and Codex. **Chooser feat** = a feat for which the player names a weapon, skill, school or power.

## Order and collisions, all cards

| Card | Size | Owns (short) | Collides with |
|---|---|---|---|
| T1 display per launch (CODEX-521) | medium | `driver.sh`, its tests | T2 (same file) |
| T2 build outside the clock | small | `driver.sh`, its tests | T1 |
| T3 ruled rows (CODEX-525) | small | `ruled_rows.tsv`, `test_ruled_rows.py` | none |
| T4 script tests in the PR check (CODEX-178) | medium | `pr-tests.yml`, `test_pr_tests_workflow.py` | T6; needs T3 first |
| T5 join script (row 5.15) | medium | new script + test | none, but needed only for new books |
| T6 split the root slow tier (row 5.15, optional) | small | `pr-tests.yml`, `test_pr_tests_workflow.py` | T4 |
| T7 gnome knowledge pick (row 5.8) | medium, cause half open | `map.rs`, race trait code | any import card; any `character_hub.rs` card |
| T8 save guard for skill, school, power feats (row 5.10) | medium | `feat_catalog.rs`, `character_hub.rs`, `featTargetOptions.ts` | every `character_hub.rs` or create-form card (P1, P2, P3) |
| T9 wider weapon lists (row 5.10) | medium | `feat_catalog.rs` | T8 |

T1 and T2 are best ONE card for one agent: same function, same file, same tests. T3, T4 and T1+T2 can run side by side.

---

## (a) CODEX-521: two agent names on one display

**(1) Today.**
- `apps/desktop/.claude/skills/run-desktop/driver.sh` lines 38-44: fixed numbers for `default` 99, `frontend` 96, `backend` 97, `qa` 98; any other
  name gets `60 + cksum(name) % 30`. That is 30 slots.
- Proven: `for a in stc51-e8-1f stc51-e8-1p; do echo $a $(( 60 + $(cksum <<<"$a" | cut -d' ' -f1) % 30 )); done` prints 88 and 88.
- Chance that at least two of k random names collide: k=3 9.8 %, k=5 29.6 %, k=8 64 %
  (`python3 -c "p=1
for k in range(1,9): p*=(31-k)/30; print(k, round(1-p,3))"`; assumes an even hash).
- The dev-server port follows the display: `14200 + DISPLAY_NUM` (driver.sh, `DEV_PORT`). Same display = same port.
- `apps/desktop/scripts/ui-smoke/lib/driver.mjs` 47-49 `isAlive()` = `appPids().length > 0`; `appPids()` calls `driver.sh _app_pid` =
  `our_app_pids()`: every codex process whose environment holds `DISPLAY=:<our number>`. The state file of the agent is not read.
- `run.mjs` 1235-1240: if alive, it reuses the app and reads the data root from the first pid's environment. Nothing checks who launched it.

**(2) Cause.** The display is derived from a name, never claimed. Ownership is "same display number". Three separate harms follow from one collision:
1. `isAlive` adopts the other agent's app (the case on the card).
2. `cmd_launch` first calls `cmd_stop`. That ends with `kill_our_xvfb`, which has no state-file test, so a second agent that launches through
   `driver.sh` KILLS the first agent's X server. It also kills whatever holds the shared dev port (`lsof -ti:$DEV_PORT | xargs kill -9`).
3. If Xvfb cannot start because the display is taken, the check `xdotool getdisplaygeometry` still passes: the other agent's server answers.
   `xvfb_pid` is never checked. Read from the code, not reproduced.

So making only `isAlive` stricter is NOT enough: the second agent would then launch and kill the first one (harm 2).

**(3) Places the fix must reach.**
- `driver.sh`: the display and port lines at the top, `our_app_pids`, `kill_our_xvfb`, `cmd_stop`, `cmd_launch`, `_display_num`, `cmd_diagnose`.
- `CODEX_DEV_PORT` is exported before launch and read by `apps/desktop/vite.config.ts`; it must be set after the display is known.
- `verify-on-screen.sh` line 243 reads `DISPLAY_NUM` from the state file: works unchanged.
- `lib/driver.mjs` `isAlive`, `appPids`, `displayNum`: no change if `_app_pid` prints nothing without this agent's state file.
- `run.mjs` 1235 and its exit handler (`driver.isAlive()` near line 1274): no change, same reason. `--keep` still works: the state file stays.
- Tests that assume "display is known before launch": `scripts/tests/test_run_desktop_driver.sh` cases 0 to 3 (stand-in processes on `_display_num`
  with no state file), `lib/launchWindowWait.test.mjs` `freeAgent()`.
- Docs: `SKILL.md` "Concurrent agents" (from line 136; it says "overwhelming probability"), `docs/architecture/getting-started.md` 170-181.
- No print path, no DTO, no app code.

**Smallest fix.** Xvfb can choose a free display itself: `Xvfb -displayfd N` writes the number it took (`Xvfb -help 2>&1 | grep displayfd` on this host).
X's own lock makes the claim atomic. Write that number to the state file (already written at launch). Derive the port from it. An agent's display is
then "what my state file says"; no state file = no app, and `stop` kills only the pids of its own state file. `default` keeps port 1420.

**(4) Card T1. "A launched app belongs to one agent: a free display is claimed at launch and recorded."**
- Done when: new cases in `scripts/tests/test_run_desktop_driver.sh` pass: (i) the two names above, launched one after the other with the stand-in app of
  `launchWindowWait.test.mjs`, give two display numbers and two ports; (ii) a launch or stop of the second leaves the first app and its X server alive;
  (iii) `_app_pid` for an agent with no state file prints nothing while another agent's app runs. Red first against today's file
  (the test takes `RUN_DESKTOP_DRIVER=<old copy>`).
- Owns: `apps/desktop/.claude/skills/run-desktop/driver.sh`, `SKILL.md` beside it, `scripts/tests/test_run_desktop_driver.sh`,
  `apps/desktop/scripts/ui-smoke/lib/launchWindowWait.test.mjs`, the display lines of `docs/architecture/getting-started.md`.
- Tests (picker): `bash scripts/tests/test_run_desktop_driver.sh`; `(cd apps/desktop && npm test -- scripts/ui-smoke/lib/appDataIsolation.test.mjs scripts/ui-smoke/lib/launchWindowWait.test.mjs)`;
  `bash scripts/verify.sh --local --only driver-selftest`.
  The picker, given only `driver.sh`, names the shell test but NOT `launchWindowWait.test.mjs` (it reaches the file through `driver.mjs`). Run it by hand.
- Must not touch: the isolated data root rules (`resolve_data_env`), `run.mjs` row logic, `spec.json`.
- Size: medium. Few lines, but launch, stop and three tests share the assumption.
- Parallel: yes with all but T2. While it is being built, other agents' screen runs use their own tree's `driver.sh`; an old and a new copy on one
  host can still meet on a display, because the old copy kills by number. Land it before parallel screen runs start.

**(5) Operator question.** None.

**(6) Does not cover.** Two agents with the SAME name (they share a state file). Orphan X servers of an agent that lost its state file: today the next
launch on that display reaps them; with free displays they stay until someone kills them. Xvfb versions on the test machines were not checked.

---

## (b) The cold desktop build runs past 900 s

**(1) Today.**
- `driver.sh` `LAUNCH_TIMEOUT_SECS` default 900. `cmd_launch` starts `npx tauri dev` and polls once a second for the app process. Compile time counts.
- `run.mjs` 1190-1192 sets `CARGO_PROFILE_DEV_OPT_LEVEL=2` and `CARGO_PROFILE_DEV_DEBUG=0`. A build folder filled by a plain `cargo build` or `cargo test`
  does not match, so the first screen run in a tree is cold even when the tree was built before.
- `buildSidecar()` (`run.mjs` 594) runs before the clock, but only builds `pcg_import`, and only for rows that need it.
- Run outputs say "killed at 915/917" or "916/917": the last unit is the app crate. On timeout the EXIT trap calls `cmd_stop`, which kills the whole process tree.
  So each timed-out launch also throws away the almost finished last unit.
- 9 recorded firings since 2026-12-07 under 3 keys
  (`cat docs/retro/events/*.jsonl | grep -cE '"recurrence_key": "(ui-smoke-cold-build-launch-timeout|cold-build-launch-timeout|screen-test-launch-timeout)"'`).
  One of the nine is a wait for a cargo slot and one a 12 min 15 s first build, by their text; the fields hold the minutes lost.
- STC-51 worked around it by hand: `RUN_DESKTOP_LAUNCH_TIMEOUT=3600` in its commands (`docs/stc/stc-51-ui-testing-fixes/acceptance-and-verification.md` line 67).

**(2) Cause.** One clock covers two things: compiling (minutes to tens of minutes, load-dependent) and starting (seconds). Found, from the code and the events.
How long a cold build at opt-level 2 takes was not measured; it is over 900 s at loads 12 to 29 by the events.

**(3) Places.** `driver.sh` `cmd_launch` (one loop) serves both callers: `run.mjs` and `verify-on-screen.sh` line 231. `_launch_timeout` and its test case 6.
`SKILL.md` troubleshooting. `driver.mjs` `launch()` uses `spawnSync` with no timeout, so a long build is not cut there.

**Two ways to fix.**
- A (my pick): in the loop, count a second only when no `cargo` or `rustc` runs below our own `tauri dev` pid (`descendant_pids "$tauri_pid"` exists).
  The 900 s then means "the build ended and the app did not start". Add one outer limit for the build (for example 3600 s, own variable) so a hung build ends.
  No second build command.
- B: build first, then start the clock (the retrospective's wording). Trap: `tauri dev` gets `--config` with the agent's port, and `tauri-build` has
  `cargo:rerun-if-env-changed=TAURI_CONFIG` (tauri-build 2.6.3, `src/lib.rs:472`). A plain pre-build without the same value would likely rebuild the app
  crate inside the clock: the very unit that times out. Not run.

**(4) Card T2. "The launch limit of a screen run does not count the build."**
- Done when: a new case with a stand-in `npx` that runs a process named `cargo` for longer than `RUN_DESKTOP_LAUNCH_TIMEOUT` (for example limit 3 s, build 8 s) and
  then starts the app ends with `Ready.`; a stand-in whose build ends and never starts an app still fails with the timeout text; a build longer than the outer
  limit fails and says "build". Then one real screen run of one row in a fresh build folder with no timeout variable set: its row is not `not-run`.
- Owns: the same files as T1. Tests: the same as T1. Size: small alone; do it with T1. Parallel: not with T1.
- Must not touch: the opt-level lines of `run.mjs` (they fix another problem), the window wait.

**(5) Operator question.** None.

**(6) Does not cover.** Making the build faster or shared. An outer shell limit of the calling agent (590 s in two recorded cases) still cuts the run: run it in the background.
The wait for a cargo slot in the door happens before `driver.sh` starts or inside `cargo`; not traced.

---

## (c) CODEX-525: the ruled-rows tool puts 4 rows back

**(1) Today.**
- `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` printed `stale: explained_desktop.tsv`, `explained_desktop.tsv: 231 ruled rows`,
  `explained.tsv: 49 ruled rows`, exit 1. The file on disk holds 227 (in-memory comparison with the tool's own `merged`). `explained.tsv` agrees.
- The 4 rows a write would add: `skill.perception` and `skill.perception.misc` for the builds `cryptic` and `gunslinger` (Codex 3 higher than PCGen).
- Source table: `docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv`, last made 2026-12-13
  (`git log -1 --format='%h %ad' -- <that file>` prints `983a4e832fb`). It is a file of a closed package and out of date.
- The two rulings rows that match only these 4 table rows: `ruled_rows.tsv`, mechanisms `worn-item-skill-bonus` (fields `skill\.perception`) and
  `skill-parts-no-engine-row` (fields `skill\.perception\.misc`), both citing `Q-E1.7-9, decisions.md §2.6`.

**(2) Cause.** Codex changed (STC-51 E9.20, one fold by bonus type), the table did not, and the two rulings rows still say "ruled".

**What the operator ruled, read in `docs/stc/stc-47-pcgen-import/decisions.md` line 69:** Q-E1.7-9 covers 2 rows, the worn aeon stone's +2 on `sf_mechanic`.
Those 2 rows are in `explained.tsv` under a third rulings row, `pcgen-omits-a-worn-item-skill-bonus`, and stay. The Perception pair was added to the same ruling later by
an agent's reading (`.../artifacts/tail/triage-run-5.md` lines 344-348: "if Q-E1.7-9's rule covers it"). It was not that case: both builds wear Eyes of the Eagle
(+5 competence on Perception, PCGen `cr_equip_magic_items.lst:153`) and Bracers of Falcon's Aim; PCGen counts only the 5, Codex had added 3 more. The 3 is a competence bonus too
(`BONUS:SKILL|Perception|3|TYPE=Competence`, `grep -rhn "Falcon's Aim" $PCGEN_REPO_DIR/data/pathfinder --include='*.lst'`), and two bonuses of that type do not stack. PCGen was right. No operator ruling is overturned by the fix.

**(3) Three fixes, all tried in memory; each makes both ledgers agree:**
- `status` `ruled` -> `fix` on the two rulings rows. My pick: `fix` is the tool's own word for "PCGen is right, Codex changed". It withdraws nothing else, because
  the decision text is still carried by the third, `ruled` row. Write a new decision text so a reader sees why ("both bonuses are competence and do not stack").
- delete the two rulings rows (loses the history);
- delete the 4 rows from the STC-47 table (edits a closed package's artifact; and a remade table drops the rows by itself).
Reach: the gates `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` (`LEDGER`, line 68) and `crates/codex-ingest/tests/pcg_import_parity.rs` read the
`explained*.tsv` ledgers, which do not change. No app code.

**(4) Card T3. "The ruled-rows tool and the ledgers agree, and a test keeps them so."**
- Done when: `ruled_rows.py --check` exits 0; `git diff --stat` shows no change in `explained.tsv` or `explained_desktop.tsv`; a new test in `test_ruled_rows.py` runs `main(["--check"])`
  on the committed files (red today, green after); and `python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py` from the repo root works.
  That last form fails today with an ImportError (logged 2026-12-29 by `stc51-e9-17`), and it is the form the picker prints. One `sys.path.insert` line fixes it.
- Owns: `scripts/oracle_harness/pcg_import_parity/ruled_rows.tsv`, `.../test_ruled_rows.py`.
- Tests: the unit test above and `ruled_rows.py --check`. The picker also lists, because they name the file, `cargo test ... -- pcg_import_parity_desktop::`,
  `cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::`, `--test pcg_import_parity` and `scripts/tests/test_oracle_harness.py`. The Rust gates read the ledgers, which stay byte-equal:
  leave those to the PR check and say so in the receipt.
- Must not touch: any other rulings row, the ledgers, the STC-47 folder.
- Size: small (two cells and one test). Parallel: yes. Land before T4, so T4's job can run the new test.

**(5) Operator question.** None. **(6) Does not cover.** The other 432 rows of the 436-row table (`awk 'NR>1' <table> | wc -l`) were not checked for more out-of-date rows
beyond what `--check` compares. The new test turns red if a later change removes a difference: that is wanted.

---

## (d) CODEX-178: the Python script tests run in no gate

**(1) Today.**
- 113 files `scripts/tests/test_*.py` (`git ls-files 'scripts/tests/test_*.py' | wc -l`), 1,698 `def test_` lines
  (`grep -c 'def test_' scripts/tests/test_*.py | awk -F: '{s+=$2} END{print s}'`; not the same as tests run: subclasses and loops).
- 20 of the 113 are named in a non-comment line of `scripts/verify.sh`; 93 are in no stage
  (`for f in scripts/tests/test_*.py; do grep -v '^ *#' scripts/verify.sh | grep -q "$(basename $f)" || echo $f; done | wc -l`).
- **The gap is wider than the card says.** No workflow runs `verify.sh` except `--only packs-full` (`grep -n 'verify.sh --' .github/workflows/*.yml`). So even the 20 run in no
  required check, only when somebody runs `verify.sh` by hand.
- Also in no workflow: `scripts/oracle_harness/pcg_import_parity/test_*.py` (2), `scripts/tranche/tests/` (1), the 6 shell tests `scripts/tests/test_*.sh` (each has a `verify.sh` stage).
  `tools/release/test_*.py` do run (`release-tooling-tests.yml`, only when its paths change).
- State of the set: the 7 failures on the card (2026-12-17) were fixed in STC-48 (commit `d62f0e56b81`); later receipts say `Ran 1453 tests in 245.070s`, `OK (skipped=15)`
  (`git grep -n 'Ran 1453' -- docs/stc`). **Not known today**: STC-49, 50 and 51 came after and no gate ran the set. Expect some red.
- The operator's comment on the card (2026-12-17): "STC-49 is already closed. Do it as part of this package." The card still carries `STC-49-intake` and `todd-review`, state `Submitted`.

**(2) Cause.** Never wired.

**(3) Places for the fix.**
- `.github/workflows/pr-tests.yml`: a new job, and `report` (`needs`, its env and its `test` lines), and the header comment.
- `scripts/tests/test_pr_tests_workflow.py`: pins the exact `needs` list (line 111) and the pass rules (lines 172-189). Must change in the same commit.
- Its twin `test` job in `publish-tester-release.yml`: the header of `pr-tests.yml` says to change both. The twin already differs (no packs-full, no slow tier), so one line in the header is enough.
- What the job needs, read from the tests:
  - full git history (`fetch-depth: 0`): `test_derive_derived_evaluator_fixtures.py` runs `git show 283850c13:...` whenever the PCGen data is present;
  - the pinned PCGen data (same step as the other jobs); without it tests in at least 7 files skip (`grep -lE 'HAVE_|no pinned PCGen|oracle_available' scripts/tests/test_*.py | wc -l` prints 7);
  - `jsonschema` and `yaml` (imports in `test_pack_schema_examples.py`, `test_fast_linker.py`, `test_pr_tests_workflow.py`); versions on the runner not checked, so install them with pins;
  - `cargo` for `test_cargo_shards.py` (a tiny scratch crate) and `node` for one class. Both are on the GitHub runner image by my knowledge; not checked. No test compiles this repo unless
    `RUN_CARGO_INTEGRATION_TESTS=1` or `CARGO_TARGET_DIR` is set: leave both unset.

**Smallest wiring (my pick).** One new job `script-tests` in `pr-tests.yml`, same skip rule as the others (docs-only pull requests skip it):
`python3 -m unittest scripts/tests/test_*.py`, then `python3 -m unittest discover -s scripts/oracle_harness/pcg_import_parity -p 'test_*.py'`.
No new `verify.sh` stage: `verify.sh` is on the "run everything" list of the picker, and rule 10 of `AGENTS.md` says not to run locally what the PR check runs. The card asks for a stage as
well; I would leave it out. Cost: about 4 to 5 minutes beside jobs of up to 47 min, so no longer wait (estimate, from the 245 s above).

**(4) Card T4. "The PR check runs every Python script test."**
- Done when: a pull request shows the new job with `Ran N tests ... OK`, N printed, and `report` depends on it; `test_pr_tests_workflow.py` asserts the job, its command and the report rule;
  a scratch commit with one failing script test turns the check red (one push, then reverted).
  First step of the card: run the set once through the door and list each failure with its cause. Fix each, or delete a test whose subject is gone (with its inventory row).
- Owns: `.github/workflows/pr-tests.yml`, `scripts/tests/test_pr_tests_workflow.py`, and by claim each red test file found.
  Red in a data or engine file another card owns: file it, do not fix it here. `docs/testing/test-inventory.*` only if a file goes.
- Tests (picker on `pr-tests.yml`): `python3 -m unittest scripts/tests/test_fast_linker.py scripts/tests/test_local_test_profile.py scripts/tests/test_pr_tests_workflow.py`; plus the whole set once.
- Must not touch: `scripts/verify.sh`, the other jobs' steps.
- Size: medium, and only because the number of red tests is not known. The wiring alone is small.
- Parallel: yes, except T6. Land it LAST of the tool cards, or each open branch meets the new check before its fix.

**(5) Question for the operator: what about the 6 shell self-tests?** (1) Leave them out, the card is about Python (my pick). (2) Add them to the same job; `test_run_desktop_driver.sh` then needs Xvfb and xdotool installed.
(3) Run all `*-selftest` stages of `verify.sh` in the job.

**(6) Does not cover.** I did not run the set (this step is read-only), so today's red list is unknown. Which tests skip on a runner was read, not seen.

---

## (e) Row 5.15: STC-50 retrospective section 8

Section: `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md` §8, 8 rows. The intake names four; all eight are here.

| Lesson | Mechanism today | Missing |
|---|---|---|
| Three missing steps into the join recipe, or a script that runs the order | The three steps are in the prose recipe: `docs/architecture/corpus-ingest.md` §"How to onboard a book", steps 5, 8, 9 | No script. `phase.sh`, named by CODEX-407 and T-39, is not in the repo (`git ls-files \| grep phase.sh` prints nothing). The 13 steps are run by hand from a closed package's `workflow-instruction.md` §5 |
| One pull request per package | STC-51 did it (#471). Nothing states it as a rule in `AGENTS.md` or the two STC skills (`grep -rn -i 'one pull request'` there prints nothing) | One sentence. For STC-53 it conflicts with many sessions: see question |
| Before a fix push, run the failed job's steps with `--no-fail-fast` | `corpus-ingest.md` part 4; the root job has `--no-fail-fast`, the desktop job has not (`grep -n 'cargo test' .github/workflows/pr-tests.yml`) | Add `--no-fail-fast` to the desktop step: one word, saves a round per extra red target |
| A test that fails on a book with no row in a generated map | The wire codes are generated (T-50 done); the other panicking maps were swept (CODEX-421 `Done`) | Nothing seen; not read deeper |
| Card `Done` at merge; a todo card `Open` at once | Prose: STC-51's agents set their own card; the skill says "set every card to Open when you create it". `scripts/merge_pr.sh` does not know YouTrack | No tool. CODEX-178, 521, 436 and 407 are `Submitted` today, which no board column shows |
| Lanes make the heavy kinds, or budget the join | The pack split plan (rulings 1, 4, 6) replaces it | Nothing for STC-52 |
| Split the root slow tier (T-66 = CODEX-436); the door leases a machine (T-1 = CODEX-345) | `slow_tier.py run root --part K/N` works already; the workflow does not use it | See below |
| Agents log events | STC-51 logged 138 agent events by its own retrospective §1 | Nothing |

**The reason for the split is mostly gone.** CODEX-436 cites a root job of 307 min. On #471 (2026-12-31) the whole root job took 47 min: core tests 21 min, slow tier 23 min
(`gh api repos/electricm0nk/codex/actions/jobs/163717599016 --jq '.steps[]|[.name,.started_at,.completed_at]|@tsv'`). Two parts would save about 11 min of 47, and the next longest job is 34 min
(`gh pr checks 471`). One run is one sample, and why it dropped was not looked up; the 307 min run may come back on a slow runner.

**Cards.**
- **T5. "One script runs the join order of a book batch."** `scripts/book_join.sh <ids>` with the steps of §5 of the STC-50 recipe plus the three, stops at the first failing step, can start from a named step.
  Done when: a dry run prints the steps in the order of `corpus-ingest.md`, a test holds the order, and the docs point to the script in place of the prose. Owns: the new script, its test, that docs section, the inventory rows.
  Size medium: about 13 steps, some with hand work between. Needed only when new Pathfinder books are joined, and the pack split may change the order. **My pick: STC-53 list**, not STC-52.
- **T6. "The root slow tier runs as two jobs."** Done when: `pr-tests.yml` has the two-part matrix, `test_pr_tests_workflow.py` asserts it, one PR shows both parts green. Small. Collides with T4: same files. **My pick: skip**, or fold into T4 as its last commit;
  add `timeout-minutes` instead. CODEX-436 then closes with the 47 min figure.
- **Board step (no repo code):** put "set the card Open when made, Done when merged, then read both back" into this package's workflow instruction; the lead does the board at reconcile as in STC-51. A script would need the YouTrack key: not worth it.
- **One word in T4:** `--no-fail-fast` on `Run desktop shell tests`.

**Question for the operator: "one pull request per package" when several sessions run at once (STC-53).** (1) One per session part, merged into `develop` by itself; the package closes on the last (my pick: it is what ruling 4 needs).
(2) One per package: sessions push to the package branch. (3) One per day.

**Does not cover.** The skills are outside this repo; a change there needs its own permission. I did not check whether the 13 recipe steps still run.

---

## (f) Rows 5.8 and 5.10

No YouTrack card exists for either (query `project: CODEX gnome` gives CODEX-472, 445, 275, none of them this). Both are only list entries in STC-51 `card-plan.json`, key `later_package`.
CODEX-450 (read, with its comments) is the card that built the weapon half of 5.10.

### 5.8 The gnome knowledge choice

**(1) Today.**
- The STC-51 operator sample, a gnome with the Gear Gnome subtype, holds a line with pool `Gnome Racial Knowledge`, key `Gnome Knowledge Selection`, `APPLIEDTO:Knowledge (Engineering)`. The import keeps it under "Lines kept as custom feats"
  (STC-51 receipt `artifacts/epic_1/E1.2_cycle_receipt.md`).
- "No data holds it" is confirmed for the key: `grep -rliE 'Gnome (Racial )?Knowledge' $PCGEN_REPO_DIR/data` prints nothing at the pin `7f818006e37`. The line comes from a PCGen data version other than the pin (a guess).
- **But the RULE behind it is in the data.** `arg_abilities_race.lst:2168` (Gear Gnome): "Gear gnomes have the academician and master tinker alternate racial traits", with `CHOOSE:SKILL|TYPE=Knowledge` and
  `ABILITY:Gnome Racial Trait|NORMAL|Gnome ~ Academician (%LIST)|Gnome ~ Master Tinker`. Academician: +2 on any single Knowledge skill. Codex holds both: `data/corpus/advanced_race_guide/race_trait_generic/gnome_racial_subtype_gear_gnome.json`,
  `data/corpus/advanced_race_guide/race_trait/gnome/gnome_academician.json`, and the rules under `data/sheet_rules/advanced_race_guide/race_trait/`.
- PCGen at the pin does not apply it either: its export of this character prints `MISC=7` for Knowledge (Engineering), the same as Arcana, History and Religion (read from the export beside the sample).
  So adding the +2 makes Codex differ from PCGen on one value and needs a ruled row.
- No Rust code names the Gear Gnome subtype or reads the Academician's chosen skill: `grep -rn -i academician src/rules_core apps/desktop/src-tauri/src crates/codex-ingest/src` gives two lines, a list of replaced traits (`race_resolver.rs:1588`) and a test row (`sheet_rule.rs:5404`).
  So a player who picks Academician in the app likely has no place to name the skill and gets no +2. **Not proven**: the app was not opened, and a generic path by rule id would not show in this search.

**(2) Cause.** Two: the key is unknown to the importer, and the trait's "one Knowledge skill" pick has (likely) no reader. STC-51 looked for a record of the line; it did not look at the trait behind it.

**(3) Places.** `crates/codex-ingest/src/pcg_import/map.rs` (`KeyRule` for `ABILITY` near line 74, the custom-feat fallback near 1872); the race trait picker `apps/desktop/src-tauri/src/race_trait_picker.rs` and `character_hub::resolve_alternate_trait_choices`;
the skill total and its parts on screen, in print, and in the save guard; `docs/architecture/pcg-import.md`; the parity ledgers outside the repo beside the operator sample.
Same shape, same gap possible: Obsessive (+2 on one Craft or Profession, the default gnome trait, `gnome_abilities_race.lst:27`), which every plain gnome has.

**(4) Card T7. "A gnome's chosen Knowledge skill gets its +2."**
- Step 1, a probe (small): with a saved gnome that has Academician, print the Knowledge (Engineering) parts. If the +2 and a pick exist, only the import half remains.
- Done when: importing a gnome file with the line above (a made fixture, not the sample) leaves no "kept as custom feat" line, and Knowledge (Engineering) shows +2 with the source named on the sheet and in the print; another Knowledge skill does not move.
- Owns: `map.rs`, a new fixture test under `crates/codex-ingest/tests/`, and after the probe the race-trait files it names. Tests (picker on `map.rs`): desktop bin `character_hub:: pcg_sample_dir_import::`; ingest lib `pcg_import::fixtures_tests:: pcg_import::map::`;
  the `pcg_import_*` integration targets of `codex-ingest`; 92 slow tests stay with the PR check.
- Must not touch: converted data by hand. Size: small if the probe finds a reader, medium if a pick must be built. Parallel: not with another card on `map.rs` or `character_hub.rs`.

**(5) Operator question.** PCGen prints no +2 here, the book grants it. (1) Follow the book, one ruled difference (my pick, as in the earlier "Codex's way" rulings). (2) Only make the import line readable, no number. (3) Leave it.

### 5.10 Save guard for skill and school feats; wider lists (STC-51 D-19)

**(1) Today.**
- `feat_catalog.rs` 1436 `weapon_target_refusal` refuses only weapon feats. Called at two places: creation (`character_hub.rs` 2090) and `add_feat_selection_enforcing_prerequisites_at_root` (`character_hub.rs` 6195; sheet and level-up).
- The engine knows 15 chooser feats (`CHOOSER_FEAT_CONTRACTS`, `src/rules_core/feat_effects.rs` 1631; count: `awk '/pub const CHOOSER_FEAT_CONTRACTS/,/^];/' src/rules_core/feat_effects.rs | grep -c 'feat_key:'`): Skill Focus and Master Craftsman (skill),
  Spell Focus and Greater Spell Focus (school), Expanded Knowledge (power), and 10 weapon feats. Any text is accepted for the first five, and no target at all.
- The player rarely meets the hole: the sheet and the level-up always open the "which one?" step for any chooser feat (`CharacterSheet.tsx` 3057 and 3324).
- **What a player does see:** at creation a skill, school or power feat cannot be picked: `manageItems.ts` 151-158 marks it not qualified, "Choose this feat's skill target on the sheet after creation".
- And: Weapon Specialization, Greater Weapon Focus, Greater Weapon Specialization, Improved Critical, Martial Weapon Proficiency, Rapid Reload and Improved Natural Attack offer the same core table (106 rows by `python3 -c "import json;print(len(json.load(open('data/rules_tables/crb/weapon_tables/WEAPON_TABLE.json'))['rows']))"`).
  So Weapon Focus (Estoc) works and Weapon Specialization (Estoc) is refused. PCGen's own rules (`cr_feats.lst`, lines 88-185): Weapon Specialization and Greater Weapon Focus = the weapons of the character's Weapon Focus; Greater Weapon Specialization = those of Weapon Specialization;
  Improved Critical = weapons the character is proficient with; Martial Weapon Proficiency = martial weapons not yet held; Rapid Reload = three crossbows; Greater Spell Focus = the schools of Spell Focus; Master Craftsman = Craft or Profession with 5 ranks.
- The school list and the skill list exist only in the front end (`featTargetOptions.ts` `SPELL_SCHOOLS`, `skillTargetOptions`). A backend guard needs a list in Rust.

**(2) Cause.** A scope line on purpose (D-19), not a defect.

**(3) Places.** `feat_catalog.rs`; the two call sites; `main.rs` if a command is added; `pf_catalog_dump_hash.rs`; `featTargetOptions.ts`, `manageItems.ts`, `CreateCharacterForm.tsx` (its weapon select near 501), `CharacterSheet.tsx` 4140-4160.
Tests that hold the OLD rule and must flip: `a_skill_chooser_feat_with_no_target_still_saves` (`character_hub.rs` 19223) and the calls at 19354-19355 (Skill Focus with no target). `pf1_adapter.rs` 3368 calls the unguarded inner function and stays.
The import writes picks directly, past the guard; keep that, so old and imported characters still load.

**(4) Cards.**
- **T8. "Every chooser feat names a real target, and can be taken at creation."** Done when: Skill Focus, Spell Focus, Greater Spell Focus, Master Craftsman and Expanded Knowledge with no target, or one not on their list, are refused at creation, on the sheet and at level-up; the create form asks for the
  skill or school under Feats as it does for a weapon; a saved character that already holds Skill Focus with no target still loads and saves other changes. Owns: `feat_catalog.rs`, `character_hub.rs`, `manageItems.ts`(+test), `featTargetOptions.ts`(+test), `CreateCharacterForm.tsx`, `CharacterSheet.tsx`.
  Tests (picker on the four main files): desktop bin modules incl. `character_hub:: feat_catalog::`, `--test commands_off_main_thread`, `(cd apps/desktop && npm test -- src/characterHub/featTargetOptions.test.ts src/characterHub/manageItems.test.ts)`; 236 slow tests stay with the PR check.
  Must not touch: feat numbers in `feat_effects.rs`. Size medium. Parallel: NO with P1, P2, P3 (create form, `character_hub.rs`). Run after them.
- **T9. "Each weapon feat lists the weapons its rule allows."** Done when: with Weapon Focus (Estoc) held, Weapon Specialization and Greater Weapon Focus list Estoc and nothing the character has no Weapon Focus in; Rapid Reload lists crossbows (and firearms, if the loaded book says so: look it up); Improved Critical offers Estoc.
  Owns: `feat_catalog.rs`, and the call sites because the list now needs the character's picks. After T8, same agent. Medium: one rule per feat.

**(5) Operator question: how far for STC-52?** (1) T8 and the "same weapon as Weapon Focus" half of T9 (my pick: both are things a player hits). (2) T8 only. (3) Both in full. By ruling 12 both fall behind P1 to P5 if time runs short.

**(6) Does not cover.** The app was not opened. Feats that carry a choice in the books but are not among the 15 (the engine computes nothing from them) were not counted. Starfinder feats were not read. Creation picks for the choice-of-power feat may need the psionic catalog; not read.

---

## Does not cover (whole item)

- No build, no test run, no screen run. Every "done when" is a proposal.
- Whether the other 2 parity ledgers outside the repo (beside the operator samples) agree with the tool.
- CODEX-473 (dropped leases): not in this item.
