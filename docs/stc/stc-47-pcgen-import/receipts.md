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
- FINAL-FIGURE: the lead runs the tool again at the merged head and appends its block. Command as above, with the merged head's SHA.

### STC-47 E7.3 claims self-check (DRAFT; the read-only `opus` refuter has not yet read it)

Every line added to the four pages was read as a claim and checked by `git grep -n` or by reading the function. Checked claims with file:line: `/home/ubuntu/cargo-target/stc47-handoff/tail/arch-claims.md` (outside the repo). Own lines removed or corrected before commit: 7; older `status.md` claims found stale and corrected: 2 (each listed there). Open claims: 0. FINAL-FIGURE: the lead dispatches the card's second `opus` agent (read-only) and records its verdict here as the critic's receipt (the line E7.3's acceptance awk reads).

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
