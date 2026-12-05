---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
date: 2026-12-03
status: planning — schema only; no receipt yet
---

# STC-45 Receipts

§1 holds the receipts the closure scripts append (architecture truth-up and its claims critic at E7.3; graphify
at E7.4). §2 defines the per-cycle receipt every dispatched card writes (`workflow-instruction.md §7`). §2 ends
at the line `<!-- end of schema -->`; the script generator copies §2 up to that line and nothing after it.

## 1. Closure-script receipts

Each block is appended **under the heading `## 3. Appended blocks`**, never inside §2.

(no receipts yet)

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

(none)
