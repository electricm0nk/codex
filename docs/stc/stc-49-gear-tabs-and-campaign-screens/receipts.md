---
canonical: true
bundle_id: STC-49
slug: gear-tabs-and-campaign-screens
canonical_branch: tranche-49
date: 2026-12-15
status: index of the card receipts; the cycle receipts are the evidence
---

# STC-49 Receipts

Each card writes `artifacts/epic_<n>/CODEX-<n>_cycle_receipt.md` (`workflow-instruction.md §7`). This file indexes them.
Count: `find docs/stc/stc-49-gear-tabs-and-campaign-screens/artifacts -name '*cycle_receipt.md' | wc -l`.

| Epic | Cards (YouTrack) | Folder |
|---|---|---|
| E0 | CODEX-54 | `artifacts/epic_0/` |
| E1 | CODEX-55, 56, 57 | `artifacts/epic_1/` |
| E2 | CODEX-58, 59, 60 | `artifacts/epic_2/` |
| E3 | CODEX-61, 62, 63, 64 | `artifacts/epic_3/` |
| E4 | CODEX-65, 66, 67, 81 | `artifacts/epic_4/` |
| E5 | CODEX-68, 69, 70, 71 | `artifacts/epic_5/` |
| E6 | CODEX-72 (independent check), 73 (UI smoke, 289 of 289) | `artifacts/epic_6/` |
| E7 | CODEX-74 (scan), 75 (retrospective), 76 (sweep), 77 (this release surface) | `artifacts/epic_7/` |

Found-work cards have receipts under `artifacts/found/`. The E7.5 pull request receipt is `artifacts/epic_7/CODEX-78_cycle_receipt.md`; the E7.6 graph receipt is `artifacts/epic_7/CODEX-79_cycle_receipt.md`.

## Closure-script receipts

(none: E7.3 of this package is the branch and worktree sweep, `artifacts/epic_7/CODEX-76_cycle_receipt.md`.)
