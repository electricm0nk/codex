# STC-44 artifacts

Per-epic receipts and evidence. Each dispatched card writes `<epic>/<card-id>_cycle_receipt.md` (schema:
`../receipts.md §2`) and keeps its logs, JSON and map files beside it under `<epic>/<card-id>/`. Directories are
created by the first card that writes into them. Nothing here may hold an operator's sample file or personal
data; receipts carry commands and counts.

| Directory | Holds |
|---|---|
| `cycle_0/` | `C0_cycle_receipt.md` (pre-launch checklist and placeholder gate output); `gen_workflow.py` and `workflow.js` (written by the lead before every run); C1 and C2 receipts |
| `epic_0/` | `timing-baseline.json` / `.md` (E0.1, with the cause of the local/CI gap and the skip-difference list); `test-census.tsv` (E0.2); `guard-baseline.json` and the 60-line hand check (E0.3); `run-plan.md` (E0.4); E0.G's receipt quoting the reply |
| `epic_1/` | E1.x receipts, each with before/after timing; `timing-after.md` (E1.MC; DEF-1 to DEF-3 wait for it) |
| `epic_2/` | E2.1's receipt with the five `N passed` lines |
| `epic_3/` | `verdicts.tsv` and its shard files (E3.1); `delete-list.md` (E3.2, for the operator at E3.G); E3.G's receipt; `rename-map.tsv` and the script that applied it (E3.4); the conservation lines; the Run A report's inputs |
| `epic_4/` | `identifier-map.tsv` (E4.3); `folder-map.tsv` (E4.4) and the scripts that applied them; the list of names escalated for a ruling, if any |
| `epic_5/` | The closure-readiness report (every gate's output); E5.2 and E5.3 receipts (PR number, merge SHA, publish run) |
