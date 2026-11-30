# Cycle C0 — C / package launch

- **Card ID:** C0   **Model:** lead (the orchestrating session)   **RETRO_ACTOR:** stc44-author
- **Base SHA:** e301d33e69 (`origin/develop`)   **Lane / tree:** lead / `.worktrees/tranche-44`
- **Files touched:** this package only, and `docs/retro/events/stc44-author.jsonl`
- **Pre-launch checklist (`workflow-instruction.md §1`), run 2026-11-30:**
  1. `test -s docs/stc/stc-44-test-and-package-hygiene/kanban.md && echo KANBAN_OK` → `KANBAN_OK`
  2. `git ls-remote --heads origin tranche-44 | awk 'END{print NR}'` → 0 before the push; the push follows this commit
  3. `git merge-base --is-ancestor 9c51a0fbb3 origin/develop && echo P1_ok` → `P1_ok`
  4. `gh auth status` → logged in
  5. `git status --porcelain | awk 'END{print NR}'` → 0 in `.worktrees/tranche-44`
  6. doctrine files → `ok`
  7. `ls "$HOME/workspace/outbox/codex/samples/" | awk 'END{print NR}'` → 8; `bash scripts/fetch-pcgen-oracle.sh --check` → exit 0, prints the two exports
  8. `df -h /` → 1.3T free
  9. `git worktree list` → the main checkout (`develop`) and `.worktrees/tranche-44`
  10. scope accepted 2026-11-30 (`scope-draft.md` status line); launch ordered by the operator 2026-11-30 ("launch")
- **Placeholder gate (`workflow-instruction.md §9`):** tokens found, with counts: <build>(2) <card-id>(11) <card>(4) <cmd>(2) <command>(2) <description>(5) <epic-start>(2) <epic>(8) <file>(2) <lane>(8) <list>(2) <log>(2) <major>(2) <n>(25) <path>(2) <pidfile>(2) <run>(8) <sha>(3) <slug>(7) <stage>(2) <text>(6) <type>(2) <value>(2). Every token is in class (a) except `<run>`, class (b). No class (c).
- **Script:** `artifacts/cycle_0/gen_workflow.py` + `workflow.template.js` → `workflow.js` (35 cards; `awk '/agent\(/ && !/model:/' workflow.js` prints nothing).
- **Does not cover:** the script's semaphores and lane locks are not unit-tested; run 1 is their first use and the lead checks `git log origin/tranche-44` after it.
- **Status:** complete
