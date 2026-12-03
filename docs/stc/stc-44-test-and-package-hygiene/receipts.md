---
canonical: true
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
date: 2026-11-30
status: planning — schema only; no receipt yet
---

# STC-44 Receipts

§1 holds the receipts the closure scripts append (architecture truth-up and its claims critic at E5.2; graphify
at E5.3). §2 defines the per-cycle receipt every dispatched card writes (`workflow-instruction.md §7`).

## 1. Closure-script receipts

Each block is appended by the script, never hand-edited except to add a second, hand-mapped block when the
truth-up script maps 0 docs. A graphify receipt records the indexed SHA, the empty `git status --porcelain` taken
immediately before the run, and the node counts before and after.

(no receipts yet)

## 2. Per-cycle receipt (every dispatched card)

**Path:** `artifacts/<epic>/<card-id>_cycle_receipt.md`, where `<epic>` is `cycle_0` for C0 – C2 and `epic_0` …
`epic_5` for E0 – E5. Evidence beside it under `artifacts/<epic>/<card-id>/` (logs, JSON, map files).

**Schema** (every field present; "n/a" with a reason where a field does not apply):

```markdown
# Cycle <card-id> — <epic> / <text>

- **Card ID:** <card-id>   **Model:** opus | sonnet   **RETRO_ACTOR:** stc44-<card-id>
- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Lane / tree:** <lane> / <path>
- **Files touched:** <list>, or for a population card the map file and its row count
- **FILES YOU OWN closure check:** <callers, registrations, second call sites listed before the first write>
- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
- **GREEN (same command, output, `N passed` line):** <text>
- **Figures:** <value> — <text: predicate and denominator> — <command> (a second implementation when it moves a baseline)
- **Row-count command output:** <the literal output of the count run on this card's own artifact>
- **Timing (every E1 card, E3.4, every MC):** before / after / command / cold or warm / `pgrep -x cargo` count before the run
- **Conservation (every card that changes which tests exist):** tests run before − deleted − merged away − moved to slow = tests run after, with the four commands
- **Build scope verified:** root | apps/desktop/src-tauri | frontend | scripts — with the log path and the SHA it ran at; every `test result: FAILED` attributed to its `Running` line by name
- **Identifier audit:** OK_NO_BUNDLE_TAGS | <list, each attributed to its commit>
- **Wired-integration four-check audit:** OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS, or the hits; raw output pasted below
- **Read (instrument and rename cards):** <what was run and read; the random-sample command>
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
and the four-check audit over the whole epic's diff. **Gate receipts (E0.G, E3.G)** quote the operator's reply
verbatim with its date.

A receipt that lacks any of `closure check`, `RED`, `Does not cover` fails the lead's check when the card returns
(`workflow-instruction.md §2.2`).

- cycle_id: 2026-12-03T10:47:23Z
  row_or_kind: architecture:truth_up
  bundle: STC-44
  branch: 08e2677437782d8acc64a8b48968890ebf04a51d
  integration_target: develop
  branch_tip_before: 08e26774
  branch_tip_after: 08e26774
  diff_path_count: 10989
  docs_touched: []
  stub_graduations: []
  stub_regressions: []
  obsolete_removals: 0
  cited_path_check: fail
  relative_link_check: pass
  evidence_tier_before: (recorded by operator at receipt read time)
  evidence_tier_after: (recorded by operator at receipt read time)
  receipt_note: no architecture impact — diff is outside architecture scope
