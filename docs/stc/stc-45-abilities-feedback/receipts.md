---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
date: 2026-12-03
status: active — §3 holds the E7.3 architecture truth-up receipts
---

# STC-45 Receipts

§1 holds the receipts the closure scripts append (architecture truth-up and its claims critic at E7.3; graphify
at E7.4). §2 defines the per-cycle receipt every dispatched card writes (`workflow-instruction.md §7`). §2 ends
at the line `<!-- end of schema -->`; the script generator copies §2 up to that line and nothing after it.

## 1. Closure-script receipts

Each block is appended **under the heading `## 3. Appended blocks`**, never inside §2.

E7.3 (2026-12-06): three blocks under §3 — the tool's own receipt, the hand-mapped receipt, the claims critic.

## 2. Per-cycle receipt (every dispatched card)

**Path:** `artifacts/<epic>/<card-id>_cycle_receipt.md`, where `<epic>` is `cycle_0` for C0, C1 and `epic_0` …
`epic_8` for E0 – E8. Evidence beside it under `artifacts/<epic>/<card-id>/` (logs, JSON, map files).

**Schema** (every field present; "n/a" with a reason where a field does not apply):

```markdown
# Cycle <card-id> — <epic> / <text>

- **Card ID:** <card-id>   **Model:** opus | sonnet   **RETRO_ACTOR:** stc45-<card-id>
- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Lane / tree:** <lane> / <path>
- **Files touched:** <list>, or for a population card the map file and its row count
- **FILES YOU OWN closure check:** <callers, registrations, second call sites listed before the first write>
- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
- **GREEN (same command, output, `N passed` line):** <text>
- **Figures:** <value> — <text: predicate and denominator> — <the exact command> — <scope: `--workspace` or not; if not, the crate, package or path it ran on> (a second implementation when it moves a baseline)
- **Row-count command output:** <the literal output of the count run on this card's own artifact>
- **Timing (when the card states one):** value / command / cold or warm / `busy` from the JSON
- **Tests added, with their inventory rows:** <paths>
- **Saved-shape check (a card that changes a saved file):** <the old-file test and its `N passed` line>
- **Licence step (a card that writes `data/`):** <the 5th audit's two tails>
- **Samples:** no sample file, name or text is in this receipt or the commit — <the check command>
- **Build scope verified:** root | apps/desktop/src-tauri | frontend | scripts — the exact command run in each, and its scope (`--workspace` or not; if not, the crate, package or path) — with the log path, the SHA it ran at and the host it ran on (`guest test-01` / `guest test-02`, or `local: <reason>`, from `scripts/run_tests.sh`'s result file); every `test result: FAILED` attributed to its `Running` line by name
- **Identifier audit:** OK_NO_BUNDLE_TAGS | <list, each attributed to its commit>
- **Wired-integration four-check audit:** OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS, or the hits; raw output pasted below
- **Read (screen, print, census, data and import cards):** <what was run and read; the random-sample command>
- **Movement, four buckets:** closure / reclassification / reachability / measurement-correction
- **Rulings and defaults applied:** <decisions.md section or D-id, and the alternative not taken>
- **Does not cover:** <the shapes this proof does not exercise, with the population and its denominator>
- **Status:** complete | partial | blocked-escalated | declined
- **Remainder (partial only):** <every remaining item by sub-cause; the populations sum to the total>
- **Retro events emitted:** <types and counts, or "none">
- **Discovered cards:** <ids added to kanban.md + epic-breakdown.md §0 + the G-CL count, same commit>
- **Next-cycle plan:** <text>
```

**MC receipts add:** the epic's retro summary, the lane sweep's found and removed counts, the timing table so far,
and the four-check audit over the whole epic's diff. A receipt that applies an operator reply quotes it
verbatim with its date.

A receipt that lacks any of `closure check`, `RED`, `Does not cover` fails the lead's check when the card returns
(`workflow-instruction.md §2.2`).

<!-- end of schema -->

## 3. Appended blocks

- cycle_id: 2026-12-06T11:05:57Z
  row_or_kind: architecture:truth_up
  bundle: STC-45
  branch: c2309a07d46010eafed10ebb8b5c7d1e093a61ae
  integration_target: develop
  branch_tip_before: c2309a07
  branch_tip_after: c2309a07
  diff_path_count: 5764
  docs_touched: []
  stub_graduations: []
  stub_regressions: []
  obsolete_removals: 0
  cited_path_check: pass
  relative_link_check: pass
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: no architecture impact — diff is outside architecture scope

- cycle_id: 2026-12-06T-E7.3-hand-map
  row_or_kind: architecture:truth_up:hand_mapped
  bundle: STC-45
  branch: tranche-45
  integration_target: develop (origin/develop = develop = dbf1b52b66)
  why: the tool's receipt above maps 0 docs; its README index regex expects `||` rows and reads 0 of the single-pipe table (python3 re.findall over docs/architecture/README.md -> 0)
  hand_map_command: git diff --name-status origin/develop...HEAD
  hand_map: artifacts/epic_7/e7.3/hand_map.tsv (16 docs checked, 10 edited, 6 unchanged with the reason)
  docs_touched: [corpus-ingest.md, desktop-app.md, getting-started.md, overview.md, persistence.md, release-pipeline.md, rules-data-tables.md, rules-engine.md, status.md, testing.md]
  docs_checked_unchanged: [pcg-import.md, update-and-feedback.md, homebrew-and-oracle.md, conventions.md, glossary.md, README.md]
  commits: 6e3b23abdf, 0c80e73a4b, fb1f391960
  obsolete_removals: 6 (the CodeMirror editor row; the 50/39 stage counts; the 97/267 slow tier; the 0.43 stamp and 0.22.0 version files; the 281-file package figures; the --quick examples denominator-gate and figure-provenance, stages that no longer exist)
  cited_path_check: pass (the tool's one-liner, re-run after the edits)
  relative_link_check: pass (python3 scripts/check_doc_links.py -> 0 broken relative links)

- cycle_id: 2026-12-06T-E7.3-claims-critic
  row_or_kind: architecture:claims_critic
  bundle: STC-45
  model: opus
  scope: every added line under docs/architecture/ from 9ecd01939a to fb1f391960 (artifacts/epic_7/e7.3/added_lines.tsv: 98 lines, 93 not blank)
  method: each claim re-derived on this tree by the command or source line in artifacts/epic_7/e7.3/claims_critic.tsv (33 claim groups)
  false_lines_found: 0 in the final added lines. During the pass, one committed line was imprecise and was fixed in fb1f391960 (testing.md: "fewer than 3 cargo processes" -> "fewer than RUN_TESTS_MAX_CARGO (default 3)"); two draft lines were corrected before their commit ("no CodeMirror package remains" -> "no source file imports CodeMirror and package.json names none", since package-lock.json holds 32 @codemirror entries MDXEditor depends on; "each grant's note prints on the math sheet" -> narrowed to feat_budget and ability_pool grants, since a spells_known grant is saved without its note)
  reader: one (the E7.3 agent); no second reader

- cycle_id: 2026-12-06T11:25:36Z
  row_or_kind: graphify:update
  bundle: STC-45
  branch: 538c65ec9348bf0ef8a1e58347d8d07361f233e1
  integration_target: develop
  branch_tip: 538c65ec
  graphify_exit_code: 1
  outcome: failed
  wall_clock_seconds: 0.2
  log_path: graphify-out/.truth-up-run-2026-12-06T11:25:36Z.log
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: graphify exited 1; operator to decide retry-vs-proceed (see log)

- cycle_id: 2026-12-06T-E7.4-indexed-sha
  row_or_kind: graphify:indexed_sha
  bundle: STC-45
  annotates: the graphify:update block above (2026-12-06T11:25:36Z). Its branch_tip (538c65ec) is the tree the gate ran in, not the SHA a graph indexed; no graph was built or changed.
  indexed_sha: dbf1b52b66ba30744a2ff602c729c1818a4a294b (graph.json `built_at_commit` in the lead checkout, 58767 nodes, 129042 links; unchanged by this card)
  origin_tranche_45: 538c65ec9348bf0ef8a1e58347d8d07361f233e1
  acceptance (indexed SHA = origin/tranche-45): NOT MET
  why: graphify-out/ is gitignored and exists only in the lead checkout (on develop at dbf1b52b66). A cp -a copy in the lane tree re-detects 126519 of 137984 files as new (detect_incremental; manifest hashes do not carry across trees), so an incremental run there is a full re-extraction (semantic on 4929 documents and 110 papers); this agent has no LLM backend key and no write scope in the lead checkout. The copy was deleted unchanged.
  ruling_needed: progress.md `## Open blockers`, E7.4

- cycle_id: 2026-12-06T11:33:38Z
  row_or_kind: graphify:update
  bundle: STC-45
  branch: 5325cce729b675263681f5199e87c59fc0cab1fb
  integration_target: develop
  branch_tip: 5325cce7
  graphify_exit_code: 1
  outcome: failed
  wall_clock_seconds: 0.3
  log_path: graphify-out/.truth-up-run-2026-12-06T11:33:38Z.log
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: graphify exited 1; operator to decide retry-vs-proceed (see log)

- cycle_id: 2026-12-06T-E7.4-r15-indexed-sha
  row_or_kind: graphify:indexed_sha
  bundle: STC-45
  annotates: the graphify:update block above (2026-12-06T11:33:38Z), the gate run last on a clean tree at origin/tranche-45 (git status --porcelain empty; HEAD = origin/tranche-45 = 5325cce729b675263681f5199e87c59fc0cab1fb). Its branch_tip (5325cce7) is the tree the gate ran in, not the SHA a graph indexed; no graph was built or changed.
  indexed_sha: dbf1b52b66ba30744a2ff602c729c1818a4a294b (graph.json `built_at_commit` in the lead checkout, 58767 nodes, 129042 links; read-only, unchanged)
  origin_tranche_45: 5325cce729b675263681f5199e87c59fc0cab1fb
  acceptance (decisions.md D-32): MET - the gate ran last on a clean tree at origin/tranche-45, this receipt is in receipts.md, and it names the SHA the graph really indexes (dbf1b52b66, not this release).
  forward: forward-scope-register.md P-11 (the graph refresh in the lead checkout after the merge to develop)
