---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: acceptance-and-verification
date: 2026-12-05
status: planning — no gate run yet
---

# STC-46 Acceptance and Verification

## §1 Closure gates (E7.1 runs every one on `origin/tranche-46`)

| ID | Gate | Command | Pass |
|---|---|---|---|
| G-CL | Every card complete | `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/ && $2 !~ /E7\.[1-5]/ && $5 !~ /complete/' kanban.md` | prints nothing; the row count of `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' kanban.md \| awk 'END{print NR}'` is 73 (51 at authoring plus the discovered cards E0.5, E0.6, E0.7, E0.8, E0.9, E2.7, E2.8, E2.9, E2.10, E3.6, E4.4, E5.7, E5.8, E5.9, E5.10, E5.11, E6.6, E2.11, E3.7, E0.10, E6.7 and E6.8) |
| G-1 | DoD 1: add a pack from GitHub and from a file | `cd apps/desktop/src-tauri && cargo test --locked packs::` ; the UI smoke row `settings-tab-packs-add-example-pack-from-file` (the file add); the GitHub add is card E5.8's run on the real screen and the CI job "Pack key and pull tests": a smoke row cannot type a key (corrected by the lead, 2026-12-10; the first text named 2 row ids that never existed) | all pass; the `N passed` lines quoted |
| G-2 | DoD 2: one checker, errors that say how to fix | `cargo test --locked -p codex-pack`; `cargo run -p codex-pack --bin codex-pack-check -- docs/packs/example` exits 0; the planted-error copy exits non-zero with one `Fix:` per error | as stated |
| G-3 | DoD 3: the rules written down | `ls docs/packs/{README.md,ai-start-here.md,formulas.md,build-steps.md,sheet-layout.md,versions.md,safety.md} docs/packs/schema/*.schema.json`; `bash scripts/verify.sh --only doc-links`; the README section | all present; links pass |
| G-R18 | Docs and checker agree | E1.MC's and E2.MC's two-way tables in their receipts | every rule ↔ a check |
| G-4 | DoD 4: a Pack A character made and printed | E6.5's test (local and in the PR check) | passes; printed text holds maker and licence; no number outside the explanation rows |
| G-5 | DoD 5: the tests use Pack A's real file | E6.5 with `PACK_A_REPO`/`PACK_A_TOKEN` unset | fails (R-12) |
| G-6 | DoD 6: saves follow the newest pack | E6.1's tests | pass |
| G-7 | DoD 7: Pack A uses the shared checker; v0.2.1 (was v0.2.0; D-4 widened a second time, E4.4) | `gh release view v0.2.1 -R "$PACK_A_REPO" --json assets -q '.assets[].name'`; `codex-pack-check` on the asset | one `.codexpack`; 0 errors |
| G-8 | DoD 8: no game names in new work | `bash scripts/verify.sh --only name-terms` | passes |
| G-9 | DoD 9: nothing that exists breaks | `bash scripts/verify.sh --release`; the three systems' print golden tests; compare to `artifacts/epic_0/baseline.md` | green; no test lost against the baseline |
| G-K | No key anywhere | E5.4's log test; `git log -p bcc55d4581..origin/tranche-46 \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes`, and the same with `66b71cbd2c..bcc55d4581~1` and with `origin/develop..66b71cbd2c~1` (this third range holds 0 commits since Run 0 merged into `develop`; E7.1) (E0.1 adds the token-shape check). Two commits are left out, each accepted by the operator on 2026-12-06 (`progress.md ## Operator replies`): `66b71cbd2c` (7 hits, copies of paths `develop` already holds) and `bcc55d4581` (4 hits, a copy of the `develop` README in a stored test output); 0 token shapes in both. E0.6's push hook stops a third | pass |
| G-W | Wired-integration and identifier audits | `workflow-instruction.md §6` step 5 over `origin/develop...origin/tranche-46` | every `OK_*` line |
| G-TI | Test inventory | `python3 scripts/test_inventory.py check` | passes |
| G-PN | Package names | `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` | exit 0 |

## §2 Traceability: intake → Definition of Done → cards

| Intake / ruling | DoD | Cards |
|---|---|---|
| Objective 1, item 1 (import) | 1 | E5.1 – E5.6 |
| Answer C, checker (`decisions.md §3` row 5) | 2 | E2.1 – E2.6 |
| Done 3, 5, 6, 7 (docs, schema, example, AI page) | 3 | E1.1 – E1.7 |
| Answer A (make and print) | 4 | E3.1 – E3.5, E6.1 – E6.4 |
| Answer B (tests on Pack A's file) | 5 | E6.5 |
| Saves ruling (`§4.2`) | 6 | E6.1 |
| Build beside, prove with Pack A (`§2.1`) | 7 | E4.1 – E4.3 |
| Names ruling (`§1.1`) | 8 | E0.1 |
| Not a month; build beside (`§2.2`) | 9 | E0.3, E6.MC |
| Trust ruling (`§4.5`) | 2 | E2.1, E2.4 |
| Version rule (`§4.3`) | 2 | E2.2 |
| Licence ruling (`§4.4`) | 2, 4 | E2.2, E6.4 |
| Keys ruling (`§4.6`) | 1 | E5.4 |
| Screens ruling (`§4.1`) | 4 | E1.3, E1.4, E6.2, E6.4 |
| Objective 2 (engine separate) | 8 | E0.1, `technical-design.md §1` |
| Objective 3 (work at the same time) | — | proved later, when a second pack lands; this package proves the folder line only (`risks-and-open-questions.md` Q-3) |
| Objective 4 (packs on packs) | — | later (`§2.5`) |
| Objective 5 (both packs) | — | Pack A here; Pack B later (D-20) |
