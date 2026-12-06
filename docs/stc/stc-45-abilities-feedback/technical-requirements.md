---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
artifact_type: technical-requirements
date: 2026-12-03
status: planning
---

# STC-45 Technical Requirements

## §1 Prerequisites (C0 runs each check and pastes the output)

| ID | Prerequisite | Check | State 2026-12-03 |
|---|---|---|---|
| P-1 | STC-44 is merged | `git merge-base --is-ancestor dbf1b52b66 origin/develop && echo ok` | ok |
| P-2 | `tranche-45` is on origin | `git ls-remote --heads origin tranche-45 \| awk 'END{print NR}'` → 1 | 1 |
| P-3 | The operator's samples are present, outside the repo | `ls "$HOME/workspace/outbox/codex/samples/"*.pcg \| awk 'END{print NR}'` ≥ 2 | 2 |
| P-4 | The oracle is on its pin, and has PCGen's test characters | `bash scripts/fetch-pcgen-oracle.sh --check`; `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)" && ls "$PCGEN_REPO_DIR/code/testsuite/PCGfiles" \| awk 'END{print NR}'` ≥ 1 | not run today |
| P-5 | PCGen runs on this box (Java) | `bash scripts/pcgen-run-character.sh -h` exits 0; `java -version` | not run today |
| P-6 | Disk ≥ 24 G free | `df -h /` | 1.1 T free |
| P-7 | No other writer | `git worktree list`; `git status --porcelain` in the lead's tree | checked at C0 |
| P-8 | `gh` is logged in | `gh auth status` | checked at C0 |
| P-9 | The graph is current | `ls -l graphify-out/graph.json` in the main checkout | built 2026-12-03 at `dbf1b52b66` |
| P-10 | Scope accepted | `scope-draft.md` status line | accepted 2026-12-03: "approved" |

## §2 Normative requirements

| ID | Requirement |
|---|---|
| R-1 | Every count in `technical-design.md §2.1` is refused above its maximum **in the backend**. A frontend-only check does not satisfy a card |
| R-2 | A Custom tab add never bypasses a prerequisite. A prerequisite switch never raises a count |
| R-3 | A character saved by any earlier version loads. A card that changes a saved shape adds a test that loads a file written before the card |
| R-4 | Every number on the Weapons tab, the Defense tab and the printed sheet is an engine explanation row. No rules number is derived in TypeScript or in a print block |
| R-5 | The comparison compares every value the export holds. A value Codex lacks is a difference. The committed difference count is never raised |
| R-6 | No operator sample, fetched file, character name from a sample, or sample text is committed or written into a receipt |
| R-7 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** A report is sent only after the user sees its exact text and approves it. It holds no name, biography, notes or file. Each failure outcome is shown as a failure |
| R-8 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** The import never removes a class level to make a character compute |
| R-9 | Every record that enters `data/` passes the licence step: `license`, `pi_field`, `pi_marker`, the book's `LICENSE.json`, and the 5th audit |
| R-10 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** The Drizzt exception covers one name. No book or novel text is copied. Each custom entry carries its note |
| R-11 | The corpus is not regenerated. A change to existing `data/` is made in place by a script from a committed map file |
| R-12 | The editor stores Markdown text in the same field as before. A file opened and saved with no edit is byte-identical, or the shape that changes is named and the operator rules on it |
| R-13 | User text is never passed to Typst as code |
| R-14 | Each new test file adds its row to `docs/testing/test-inventory.tsv`, named by what it checks |
| R-15 | No new code, data, fixture or script names a package or reads a path under `docs/stc/` |
| R-16 | Every dispatched agent's model is set explicitly |

## §3 Out of scope

`scope-draft.md §7`. In short: retraining and replace actions; books beyond what the test characters need;
other publishers; tree views and layout polish; a new report service; test VMs and host changes; any commit of a
sample file.
