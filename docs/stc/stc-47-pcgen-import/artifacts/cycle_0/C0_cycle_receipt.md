# Cycle C0 — cycle_0 / Launch: the preflight list, placeholders resolved, the workflow script, the run handle

DRAFT, written by the C0 builder before the lead's commit. The lead fills the rows marked *lead*.

- **Card ID:** C0   **Run:** *lead* (the run tag of `progress.md ## Run handle`)   **Models (build / refuters / fold / close):** lead (not dispatched) / none / none / none
- **RETRO_ACTOR:** stc47-c0-lead   **Lane / tree:** main / `/home/ubuntu/workspace/repos/codex/.worktrees/tranche-47`
- **Commit SHA(s):** *lead* (uncommitted at drafting)   **Base SHA:** 06593e6359 (`git rev-parse --short=10 HEAD`, equal to `origin/tranche-47`)   **Tokens held:** none
- **Files touched:** `artifacts/cycle_0/{gen_workflow.py, workflow.template.js, workflow.js, dry_run.mjs, red_checks.tsv, run_reds.py, reds.json, preflight.txt, C0_cycle_receipt.md}`. Not yet: `progress.md` (`## Run handle`, the `STC-46 SHARED LIST:` line), `kanban.md`, `README.md`, `technical-requirements.md` (the lead's).
- **FILES YOU OWN closure check:** the builder wrote only under `artifacts/cycle_0/`. One file outside it appeared as a side effect: `docs/retro/events/tranche-47.jsonl`, a derived retro event written by `bash scripts/verify.sh --local --only preflight-oracle` (§1 item 9). Untracked; the lead commits or removes it.
- **Scout refresh:** n/a (C0 has no scout)
- **Acceptance criterion (verbatim from epic-breakdown.md):**
  ```
  cd docs/stc/stc-47-pcgen-import && grep -q '^OPERATOR GO: ' progress.md && grep -q '^STC-46 SHARED LIST: ' progress.md \
   && python3 -I artifacts/cycle_0/gen_workflow.py | grep -q ': 58 cards' \
   && test -z "$(awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js)" \
   && node artifacts/cycle_0/dry_run.mjs && python3 -I artifacts/cycle_0/run_reds.py >/dev/null && echo C0_OK
  ```
  The placeholder grep lists only command or schema tokens and deferred values with a named resolution point.
- **RED (pre-change command, exit code, failing line quoted):** `test -f docs/stc/stc-47-pcgen-import/artifacts/cycle_0/workflow.js` → exit 1 at 06593e6359 (`git ls-tree --name-only 06593e6359 docs/stc/stc-47-pcgen-import/artifacts/` lists `README.md` only).
- **GREEN (same command, output):** the acceptance today exits **1**, no `C0_OK`. Each clause run alone from the package folder:

  | Clause | Exit | Why |
  |---|---|---|
  | `grep -q '^OPERATOR GO: ' progress.md` | 0 | `OPERATOR GO: 2026-12-06` (progress.md:29) |
  | `grep -q '^STC-46 SHARED LIST: ' progress.md` | **1** | the precondition of `decisions.md §8.4` is open: no line |
  | `python3 -I artifacts/cycle_0/gen_workflow.py \| grep -q ': 58 cards'` | 0 | `wrote artifacts/cycle_0/workflow.js: 58 cards, 57 dispatched, lead ['C0']` |
  | `test -z "$(awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js)"` | 0 | awk prints nothing |
  | `node artifacts/cycle_0/dry_run.mjs` | 0 | `wave dry: 57 of 57 complete; not complete: none` |
  | `python3 -I artifacts/cycle_0/run_reds.py >/dev/null` | **1** | 1 of 57 REDs exits 0: E7.2 (below) |

- **Figures:**
  - 58 board rows, 57 dispatched, 1 lead — `python3 -I artifacts/cycle_0/gen_workflow.py | tail -1` — `kanban.md`, cross-checked field by field against `spine.json` (a difference stops the generator).
  - 300 `agent()` calls, 0 without a model; peaks 5 build slots, 1 holder per slot, 1 merge, 1 per lane, 1 per token — `node artifacts/cycle_0/dry_run.mjs` (run 1 line) — the 57 dispatched cards with stand-in agents. `§2.4` says 303: see defects.
  - E4.7 build forced `partial`: 36 of 57 complete, 21 stopped (E4.7 and its 20 transitive dependants; 0 got a build agent), 201 calls — `node artifacts/cycle_0/dry_run.mjs` (run 2 lines). `§2.4` says 36 / 21 / 204.
  - 57 RED rows: 21 full, 14 proxy, 22 precondition; 56 non-zero, 1 exits 0 (E7.2), 0 timed out — `python3 -I artifacts/cycle_0/run_reds.py` stderr line — `red_checks.tsv`, run from the repo root.
  - 182 placeholder lines, 58 distinct tokens — `grep -rn '<[a-z_ -]*>' docs/stc/stc-47-pcgen-import/ --include=*.md | awk 'END{print NR}'`; tokens counted with Python `re.findall` (not `grep -o`) over the same output — the package's `.md` files before this receipt.
- **Row-count command output:** `wrote artifacts/cycle_0/workflow.js: 58 cards, 57 dispatched, lead ['C0']`
- **Population:** n/a
- **Tests added, with their inventory rows:** none (`dry_run.mjs` is the script's check, not a test file; same as STC-46).
- **Saved-shape check:** n/a
- **Names and content:** no guarded word, no book content, no sample name; `gh auth status` account and token redacted in `preflight.txt`; no guest address printed.
- **Build scope verified, once:** no cargo. `node artifacts/cycle_0/dry_run.mjs` (local) exit 0; the five §2.4 rule 9 awk checks print nothing (`preflight.txt` item 16).
- **Identifier audit / Wired-integration four-check audit:** n/a (no file under src, crates, apps, scripts, tests, tools, data)
- **Read:** `preflight.txt` — §1 items 1, 4–13, 16, 17. Item 9: the door ran the oracle stage on **guest test-01**, `PASS (oracle at pin 7f818006e3…)`: a guest holds the oracle, no local-only line is needed in the prefix. Item 11: `run_tests.sh -- true` ran on **test-01** (reason `''`, guests `{test-01: free}`); `RUN_TESTS_GUESTS= run_tests.sh -- true` ran **local**, reason `no guest configured`. test-02 was not tried (test-01 was free each time). Item 10: `CODEX_SAMPLE_DIR` unset, `CODEX_OPERATOR_PCG` unset. Item 13: 11 trees, 0 `stc47-*`; named exceptions: `release-check`, `stc-46-intake`, `stc-47-intake`, `stc45-main`, `tranche-45`, `tranche-46`, `stc46-checker`, `stc46-main`, `stc46-rules`, the main checkout.
- **Refuters:** none (lead card)
- **Movement, four buckets:** closure 0 / reclassification 0 / reachability 0 / measurement-correction 2 (§2.4 call counts 303→300 and 204→201)
- **Rulings and defaults applied:** *lead*. Builder's judgment calls:
  1. `workflow.template.js` is the §2.4 skeleton verbatim (`awk '/^```javascript$/{f=1;next} f&&/^```$/{exit} f' workflow-instruction.md`); the generator fills only `'/*PREFIX*/'`, `{ /*STAGES*/ }`, `{ /*BOARD*/ }`.
  2. Stage texts: `build` = §6 whole; `fix` = one header line ("run the nine steps … on the refuted points; return pointsRead") + §6, from §6's own sentence; the other seven = the §6.1 bullets, `refute-criterion` and `refute-damage` sharing one bullet.
  3. EXPECT `tokenRank`: the index in `spine.json token_priority`, else 1000 + board index; `laneRank` = board index; `tokens` in TOKEN_ORDER, so the board read and EXPECT compare in one order.
  4. `--rows` reads the board from stdin and needs no other file (the board agent runs it from `$HAND`).
  5. The dry run marks C0 `complete` in the stand-in board (the state at the first wave) and gives every card a stand-in RED with exit 1, so the script's proof does not depend on the tree's REDs; `run_reds.py` checks those.
  6. RED rows, STC-46's shape (cheap checks, no cargo), with a `kind` column. *proxy*: a check of the RED's cause where the RED is a cargo test. *precondition*: LEFT `<id>` (epic-breakdown.md's command) for 20 E4.13 cards and `check_difference_table.py` for E4.13; they need E0.3's table and fail today because it is absent, not for the card's reason. A row whose input file is missing prints `missing input … : not a RED` and exits **0** (the script then refuses the card) instead of a false RED: the first run showed a `test "$(awk` over the missing file `| awk …)" = 0` passes silently.
  7. E4.13 and E4.MC have no RED line: E4.13 uses its acceptance's table check, E4.MC STC-46's merge-check shape (`test -s …/E4.MC_cycle_receipt.md`).
  8. E6.5, E6.4a, E6.4b, E6.MC, E4.2 read STC-45's committed census and table (the RED figures were measured there).
- **Does not cover:** the dry run uses stand-in agents: it proves the script parses, every call sets a model, the width limits hold for agent calls in flight, and a `partial` card holds its dependants back; not that a real agent obeys its prompt, nor the cross-run lock folders. 14 proxy REDs check a cause, not the card's cargo test; 22 precondition REDs prove nothing about their card until E0.3 (and E4.10 for E4.11) has run. The placeholder sort is by hand.
- **Status:** complete
- **Remainder (partial only):** none. Item 3 (ultracode) closed 2026-12-06: the operator sent the message "Ultracode", and the lead session then showed the system line: 'The user included the keyword "ultracode", opting this turn into multi-agent orchestration — use the Workflow tool to fulfill the request.' This is a one-turn opt-in, not a standing session line; Run A is launched in that turn. The lead asks the operator again before it launches a later run, unless the standing line is shown. Acceptance command run by the lead at `c9ce064893`: prints `C0_OK`, exit 0.
  Closed since drafting: (1) `STC-46 SHARED LIST:` is in `progress.md ## Run handle` (the STC-46 lead added both entries and the pointer rule; `git merge-base --is-ancestor 20e3962f84 origin/tranche-46` exit 0). (2) E7.2's RED now reads `! grep -q 'placeholder\|STC-47 INTERIM NOTES' release-notes.md`, which fails before and after C1 (`epic-breakdown.md` E7.2 and `red_checks.tsv`); `run_reds.py` exits 0 with 57 of 57 non-zero.
  Lead's rows: item 2: the go is in `progress.md ## Run handle`, `OPERATOR GO: 2026-12-06`. Item 14: the STC-46 lead session was sent the request and answered; commit `20e3962f846d3b31c4927692fcd1a77dc9eb43cc`. Item 15: `python3 -I artifacts/cycle_0/run_reds.py` prints `57 checks run (21 full, 22 precondition, 14 proxy); 57 non-zero, 0 exited 0; 0 timed out`, exit 0.
- **Retro events emitted:** none by the builder (one derived event by `verify.sh`, above)
- **Discovered cards:** none
- **Next-cycle plan:** the lead records the shared list, runs `run_reds.py` again after C1 for E7.2, commits, launches Run A.

## Defects found in the package (not edited: outside the builder's scope)

1. `workflow-instruction.md §2.4` skeleton paragraph: 303 calls and 204 with E4.7 partial; the dry run gives 300 and 201. Derivation: 1 board + 50 checked cards × (scout, build, 2 refuters) + 5 plans + 32 folds + 55 closes + 7 fable builds = 300.
2. `§1` item 9 (`verify.sh --local`) writes `docs/retro/events/tranche-47.jsonl` into the lead's tree, so item 6 cannot print 0 after it.
3. `§2.2` "the script refuses a card that has no recorded RED", but E4.13 and E4.MC have no RED line in `epic-breakdown.md`.
4. E7.2's RED exits 0 before C1 (an ordering fact the card text does not state).
5. 24 placeholder tokens are not in `§9`'s class-(a) list: `<a> <b> <c> <class> <empty dir> <its name> <ids> <key> <scratch> <seconds> <skill> <tier> <title> <weapon>` (epic-breakdown.md), `<book> <build> <dir> <date>` (also technical-design.md, forward-scope-register.md), `<file> <json>` (technical-design.md), `<filter> <merged head> <the committed census>` (acceptance-and-verification.md), `<id>` (both). Each reads as a command or schema token (class a); none looked like class (c). `<base>`, `<run>`, `<launch date>` are class (b).
6. `§3.1` says C0's dry run prints the real first dispatch; this dry run does not (not in the builder's brief).
7. `§1` item 8: `origin/tranche-46` moved to 20e3962f84; the fence still prints `0 198`.

Status of defects 1-7, all fixed by the lead's edit pass: 1 `workflow-instruction.md §2.4` (300 and 201); 2 `§1` item 9 (the lead commits the retro file before item 6); 3 `epic-breakdown.md` E4.13 and E4.MC now carry a RED line (and `red_checks.tsv` notes); 4 E7.2 RED changed in `epic-breakdown.md` and `red_checks.tsv`, acceptance text says the final notes hold neither string; 5 `§9` class (a) list holds the 24 tokens; 6 `§3.1` says the dry run proves the script, the first dispatch comes from `gen_workflow.py` and its `--rows` mode; 7 `§1` item 8 records `0 198` at `20e3962f84`.
