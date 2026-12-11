---
canonical: true
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
date: 2026-12-05
status: planning — schema only; no receipt yet
---

# STC-46 Receipts

§1 holds the receipts the closure scripts append (architecture truth-up and its claims critic at E7.3; graphify
at E7.4). §2 defines the per-cycle receipt every dispatched card writes (`workflow-instruction.md §7`). §2 ends
at the line `<!-- end of schema -->`; the script generator copies §2 up to that line and nothing after it.

## 1. Closure-script receipts

Each block is appended **under the heading `## 3. Appended blocks`**, never inside §2.

(no receipts yet)

## 2. Per-cycle receipt (every dispatched card)

**Path:** `artifacts/<epic>/<card-id>_cycle_receipt.md`, where `<epic>` is `cycle_0` for C0, C1 and `epic_0` …
`epic_7` for E0 – E7. Evidence beside it under `artifacts/<epic>/<card-id>/`.

**Schema** (every field present; "n/a" with a reason where a field does not apply):

```markdown
# Cycle <card-id> — <epic> / <text>

- **Card ID:** <card-id>   **Model:** opus | sonnet | fable   **RETRO_ACTOR:** stc46-<card-id>
- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Lane / tree:** <lane> / <path>
- **Files touched:** <list> (lane `packa`: the Pack A repo's paths, and its branch and SHA)
- **FILES YOU OWN closure check:** <callers, registrations, second call sites listed before the first write>
- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
- **GREEN (same command, output, `N passed` line):** <text>
- **Figures:** <value> — <text: predicate and denominator> — <the exact command> — <scope>
- **Row-count command output:** <the literal output of the count run on this card's own artifact>
- **Tests added, with their inventory rows:** <paths>
- **Saved-shape check (a card that changes a saved file):** <the old-file test and its `N passed` line>
- **Names and content:** the name guard's output; no book content, no key, no guarded word in this receipt or the commit
- **Build scope verified:** the exact command run in each workspace touched, its scope, the log path, the SHA and the host (`guest test-01` / `guest test-02`, or `local: <reason>`); every `test result: FAILED` attributed to its `Running` line by name
- **Identifier audit:** OK_NO_BUNDLE_TAGS | <list>
- **Wired-integration four-check audit:** OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS, or the hits
- **Read (screen, print, schema, checker and Pack A cards):** <what was run and read>
- **Movement, four buckets:** closure / reclassification / reachability / measurement-correction
- **Rulings and defaults applied:** <decisions.md section or D-id, and the alternative not taken>
- **Does not cover:** <the shapes this proof does not exercise, with the population and its denominator>
- **Status:** complete | partial | blocked-escalated | declined
- **Remainder (partial only):** <every remaining item by sub-cause; the populations sum to the total>
- **Retro events emitted:** <types and counts, or "none">
- **Discovered cards:** <ids added to kanban.md + epic-breakdown.md + the G-CL count, same commit>
- **Next-cycle plan:** <text>
```

**MC receipts add:** the epic's retro summary, the lane sweep's found and removed counts, and the four-check audit
over the whole epic's diff. E1.MC and E2.MC add the R-18 table (every rule ↔ a check). A receipt that applies an
operator reply quotes it verbatim with its date.

A receipt that lacks any of `closure check`, `RED`, `Does not cover` fails the lead's check when the card returns.

<!-- end of schema -->

## 3. Appended blocks

(none)

- cycle_id: 2026-12-10T02:15:49Z
  row_or_kind: architecture:truth_up
  bundle: STC-46
  branch: 0662967bccb2f4dd641bc43770d60bb99e4143fc
  integration_target: origin/develop
  branch_tip_before: 0662967b
  branch_tip_after: 0662967b
  diff_path_count: 532
  docs_touched: []
  stub_graduations: []
  stub_regressions: []
  obsolete_removals: 0
  cited_path_check: pass
  relative_link_check: pass
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: no architecture impact — diff is outside architecture scope

- cycle_id: 2026-12-09-E7.3-truth-up-note
  row_or_kind: architecture:truth_up_note
  bundle: STC-46
  note: >-
    The block above is the vendored tool's own output, run as
    `python3 scripts/architecture_truth_up.py --integration-target origin/develop --receipts-md
    docs/stc/stc-46-rule-packs/receipts.md --bundle STC-46 --force` (log: artifacts/epic_7/e7.3/truth_up.log).
    origin/develop, not develop: no local `develop` branch exists in this tree (`git rev-parse --verify develop`
    fails). --force: the only dirty path was the verify run's own retro event file. Its `docs_touched: []` and
    "no architecture impact" are wrong: the tool parses 0 of the README index's 16 rows (its regex wants `||`
    rows; command in the E7.3 receipt) and its scope patterns omit crates/. The truth-up was done by hand in
    0662967bcc: 6 docs (rule-packs.md new; README.md, desktop-app.md, overview.md, persistence.md, status.md).
    Its cited-path and relative-link checks pass, as do the README's own one-liners (which also cover crates/ and data/).

- cycle_id: 2026-12-09-E7.3-claims-critic
  row_or_kind: architecture:claims_critic
  bundle: STC-46
  scope: every added line of `git diff 0247d630ba..0662967bcc -- docs/architecture` (261 lines,
    `git diff 0247d630ba..0662967bcc -- docs/architecture | awk '/^\+/ && !/^\+\+\+/' | wc -l`)
  method: >-
    (1) every backticked token on an added line looked up in the code at 0662967bcc (crates/, apps/desktop/,
    src/, scripts/verify.sh, Cargo.toml, docs/packs/) or as a path on disk: no symbol unresolved; the
    unresolved tokens were prose, SHAs, branch names and the relative names `packs/github.rs`,
    `packs/packStore.ts`, `packs/PacksPanel.tsx`, `print/layout/pack.rs`, each of which exists under
    apps/desktop/. (2) each capability claim read against its function body.
  claims_checked: >-
    read() refusals (ReadError variants; MAX_PACK_BYTES 50 MiB, MAX_IMAGE_BYTES 5 MiB); check() reports all three
    checks; RULES_VERSION 1.0 and version_rule; MAX_RECORDS 20000; SCHEMAS embedded by build.rs; codex-pack-check
    exits 1/2; store() stores only a passing pack, is_pack_id 1-64; list()/inspect() re-check at each call; load()
    refuses a failing pack; pull_with Unchanged/Stored, exactly one asset, KEY_REFUSED on 401/404; check_sources
    spawned in main.rs setup, record_check lastError shown by PacksPanel.tsx; key.rs service name, empty-key
    refusal, NO_KEY_STORE; formula FUNCTIONS (5), dice print as text, apply_effects order; pack_rows row ids and
    error lines; build_steps order/options/costs/shop; pointsLeft; apply_step refuses and leaves choices unchanged;
    warning row id; PackCharacter fields, schema_version 1, serde(default) on Choices; load refuses a newer
    schema_version and computes against the newest stored pack; list_characters newest first, unreadable file
    left out; no other module names pack-characters (grep: 0 hits outside packs/character.rs); pack layout pieces,
    "not computed", "More rows", default sheet, foot_line via frame.typ, the three systems pass none; temp-folder
    PDF and opener; command count 184 (comment-stripped parse of generate_handler!, and awk comma count 183 + 1
    entry without a trailing comma), 169 at origin/develop, 15 packs commands, `grep -c 'packs::'` = 16; pack_compute
    has no invoke(); removePack/keyToForget; addGithubPack saves a key only when typed; overview's four root packages
    (awk over Cargo.toml names); codex-pack and formula-sheet have no path dependency.
  refuted: 1 — status.md "Rule packs" row: "the build screens get rows from pack_apply_step, pack_save_character and
    pack_load_character" omitted pack_new_character (PackBuildScreen.tsx line 49). Fixed in the E7.3 receipt commit.
  not_checked: no claim was checked by running the app or a test (the card runs no cargo command); behaviour is read
    from code, not observed.

- cycle_id: 2026-12-10T02:21:34Z
  row_or_kind: graphify:update
  bundle: STC-46
  branch: tranche-46
  integration_target: origin/develop
  branch_tip: tranche-
  graphify_exit_code: 0
  outcome: success
  wall_clock_seconds: 164.4
  log_path: graphify-out/.truth-up-run-2026-12-10T02:21:34Z.log
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: graphify succeeded

- cycle_id: 2026-12-09-E7.4-graphify-note
  row_or_kind: graphify:update_note
  bundle: STC-46
  note: >-
    The block above is the vendored gate's own output, run as `BUNDLE_DIR=docs/stc/stc-46-rule-packs
    RECEIPTS_MD=<receipts.md> BUNDLE=STC-46 INTEGRATION_TARGET=origin/develop bash scripts/graphify-update.sh
    --branch tranche-46` (no `--force`, no `graphify update`). Preconditions held before the run: unfiltered
    `git status --porcelain` printed nothing; `git rev-parse HEAD` = `git rev-parse origin/tranche-46` = e15c921c2bdc6fb53bdc4c296dd1894d4d39fdb1.
    The gate's `branch_tip: tranche-` is wrong: it cut the `--branch` text to 8 characters; the SHA graphify ran
    over is e15c921c2bdc6fb53bdc4c296dd1894d4d39fdb1. The gate runs `graphify cluster-only`, which re-clusters an EXISTING graph.json and does not
    re-extract files: node count before 58767, after 58767 (`python3 -c` over graphify-out/graph.json `nodes`);
    nodes whose source_file holds `codex-pack` or `rule-packs`: 0. So the graph still describes the 2026-12-03
    extraction, not this package's code. The node-count guard did not fire (exit 0). A real re-extraction is
    `graphify update`, which the lead's note forbids, or a full semantic run, which costs money: operator's call.
    graphify-out/ is gitignored (`git check-ignore -v graphify-out/graph.json`), so the graph files are not in any commit;
    the worktree's copy was seeded from the main checkout's graph (read only there).
