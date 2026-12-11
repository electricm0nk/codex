# References — STC-44 (test and package hygiene)

| Reference | Why it matters here |
|---|---|
| `../intake.md` | the operator's items and the retrospective inputs; the package is authored from it |
| `../../../retro/sd43-market-inventory-and-abilities-retrospective.md` | SD-43 retrospective; section "Operator conversation (after closure)" sets this package's scope, section 7 lists the process changes; C1 corrects it |
| `../../../release/SD-43-market-inventory-and-abilities/` | the predecessor package (at its old path until E4.4 moves it); its `workflow-instruction.md` is the shape reference and its `artifacts/epic_7/E7.2_cycle_receipt.md` holds the local suite times |
| `../../stc-45-abilities-feedback/intake.md` | the successor's intake: what was moved out of SD-44 on 2026-11-30 |
| `../../../testing/ui-smoke-inventory.md` | the only test inventory today (UI smoke rows); E3.6 adds `test-inventory.md` beside it |
| `../../../governance/blocker-closure-doctrine.md`, `../../../governance/deferral-revisit-doctrine.md` | a blocker is cleared or escalated; a planned deferral has a condition, a checker and a cost |
| `../../../governance/no-stub-mvp-doctrine.md` | the four-check audit every code-bearing card runs |
| `../../../governance/workflow-instruction-template.md` | the repo copy of the dispatch procedure template |
| `../../../../AGENTS.md` | conduct; "Concurrency and Measurement" (E1.3 and E3.6 each add one rule to it) |
| `../../../../scripts/verify.sh` | the single verification command; four new stages land in it |
| `../../../../.cargo/config.toml` | why `jobs = 6` (the Proxmox page-cache stop); not changed by this package |
| global skills `stc-bundle-authoring` (chassis) + `stc-codex-overlay` | the STC standard this package follows; the repo-local `.claude/skills/stc-authoring` still says `docs/release/S[D]-NN` (E4.5) |
| [`../../../retro/test-and-package-hygiene-retrospective.md`](../../../retro/test-and-package-hygiene-retrospective.md) | this package's retrospective (E5.1, 2026-12-03): raw tally, the before/after timing table with every command, the figures DEF-1 to DEF-3 wait for, changes for the next bundle |
