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
