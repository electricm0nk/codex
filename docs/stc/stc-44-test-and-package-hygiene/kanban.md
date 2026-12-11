---
canonical: true
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
target_version: 0.44.0
date: 2026-11-30
board: local-file ./kanban.md
status: planning — every card `todo` at authoring
---

# STC-44 Kanban

One row per card of `epic-breakdown.md`. The dispatched agent that closes a card edits that card's row in its own
closing commit; a row moves to `complete` only with its receipt path and commit SHA in the last column.

**Status vocabulary:** `todo` · `in-progress` · `complete` · `partial` (blocks closure) · `blocked-escalated` (an
operator ruling is needed; pauses the card and its dependants; blocks closure) · `declined` (premise refuted or a
dependency is not complete; re-dispatched after the lead's correction).

**Column order is load-bearing:** the closure scan reads ID as awk field `$2`, Tier as `$4`, Status as `$5`.
**`Depends on` is load-bearing:** the script dispatches a card only when every dependency is `complete`.
**Tier** is the `model` the script sets (`opus`, `sonnet`, `haiku`); `lead` and `operator` are never dispatched as
work. **Cargo:** `no`, `1` (one slot), or `all` (all three slots: a timing run or a full sweep on a quiet box).
**Gate:** `gate` = the card writes `scripts/verify.sh` or `.github/workflows/pr-tests.yml` and holds the single
`gate` token.

| ID | Card | Tier | Status | Depends on | Lane | Cargo | Gate | Run | Receipt / SHA |
|---|---|---|---|---|---|---|---|---|---|
| C0 | Package launch: placeholder gate, push branch, write the script | lead | complete | — | main | no | — | A | `artifacts/cycle_0/C0_cycle_receipt.md` |
| C1 | Correct the SD-43 retrospective; resolution events | sonnet | complete | C0 | main | no | — | A | `artifacts/cycle_0/C1_cycle_receipt.md` |
| C2 | Version 0.44.0, release pointer, interim notes | sonnet | complete | C0 | main | no | — | A | `artifacts/cycle_0/C2_cycle_receipt.md` |
| E0.1 | Timing baseline; cause of the local/CI gap | opus | complete | C0 | speed | all | — | A | `artifacts/epic_0/E0.1_cycle_receipt.md` / `4d5b4497f2` |
| E0.2 | Test census script | sonnet | complete | C0 | tests | no | — | A | `artifacts/epic_0/E0.2_cycle_receipt.md` |
| E0.3 | Package-name guard, count only | opus | complete | C0 | guard | no | gate | A | `artifacts/epic_0/E0.3_cycle_receipt.md` / `e18a58d6c6` |
| E0.4 | Size the work; run plan with dates and target | opus | complete | E0.1, E0.2, E0.3 | main | no | — | A | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| E0.G | Operator accepts the target and the dates | operator | complete | E0.4 | main | no | — | A | `progress.md` Operator replies, 2026-12-01 |
| E1.9 | Local tests build with CI's test profile (discovered by E0.4) | opus | complete | E0.G | speed | all | — | A | `artifacts/epic_1/E1.9_cycle_receipt.md` (r3: root quiet 541.2 + 4,164.6 s; `S1` 1.80 h) |
| E1.10 | Desktop build script stops rebuilding in a worktree (discovered by E0.4) | opus | complete | E1.9 | speed | all | — | A | `artifacts/epic_1/E1.10_cycle_receipt.md` (warm desktop `--no-run`: `Compiling codex-desktop` 1 → 0, 52.2 → 10.3 s) |
| E1.1 | Shared compile cache (sccache) | opus | complete | E1.10, E3.MC | speed | 1 | — | A | `artifacts/epic_1/E1.1_cycle_receipt.md` (second tree, empty build folder, `cargo test --locked --no-run`: root 266.7 → 185.6 s, desktop 709.3 → 436.7 s; Rust cache hits 467 of 654) |
| E1.2 | Faster linker (mold) | opus | complete | E1.1 | speed | 1 | — | A | `artifacts/epic_1/E1.2_cycle_receipt.md` (same tree, `--no-run`, link time summed per link: root cold 6.0 → 4.4 s, desktop cold 19.8 → 16.0 s; wall within noise, 272.0 → 261.2 / 708.1 → 711.2 s) |
| E1.3 | Release check does not start cold | opus | complete | E1.2 | speed | 1 | gate | A | `artifacts/epic_1/E1.3_cycle_receipt.md` / `74956f79d0` (`verify.sh --release`, release tree at the same commit, `--no-run`: root 191.6 → 0.2 s, desktop 542.6 → 19.9 s; foreign build folder refused, exit 2) |
| E1.4 | cargo-nextest trial | opus | complete | E1.3 | speed | all | gate | A | `artifacts/epic_1/E1.4_cycle_receipt.md` (REJECTED: tests run equal, root 8711 = 8711, desktop 1522 = 1522, 0 failed; run step slower, root 513.9 -> 4563.7 s, desktop 206.4 -> 1052.6 s; nextest cannot list the `harness = false` desktop target; verify.sh and CI unchanged) |
| E1.5 | Re-run only failures; resumable shards | opus | complete | E1.4 | speed | 1 | gate | A | `artifacts/epic_1/E1.5_cycle_receipt.md` / `80b2a11e5e` (`scripts/cargo_shards.py`; `verify.sh --release` runs root-full, ingest-full, desktop as one shard per test target; real repo `codex-ingest`: killed in shard 61 of 175, resume replayed 60 and ran 115, 1828 passed = plain run; warm run step 488 -> 513 s) |
| E1.6 | PR check: two jobs; docs-only skip | opus | complete | E0.G | ci | no | gate | A | `artifacts/epic_1/E1.6_cycle_receipt.md` / `aa96d461d4` |
| E1.7 | Promotion-evidence check fixed or removed | opus | complete | E1.6 | ci | no | — | A | `artifacts/epic_1/E1.7_cycle_receipt.md` / `02fe93b163` |
| E1.8 | FILES YOU OWN by script | sonnet | complete | E1.7 | ci | no | — | A | `artifacts/epic_1/E1.8_cycle_receipt.md` |
| E1.MC | Epic 1 merge check; timing after; Run A report | opus | complete | E1.5, E1.8 | speed | all | — | A | `artifacts/epic_1/E1.MC_cycle_receipt.md` (warm build + run, quiet: root 630.8 s, desktop 346.2 s, together 977.0 s vs target 5,900 s, met; 8711 / 1522 passed, 0 failed; Run B re-projected 1.28 days) |
| E2.1 | Operator samples: helper, new folder, neutral variable | opus | complete | C0 | tests | 1 | — | A | `artifacts/epic_2/E2.1_cycle_receipt.md` / `c15bae01a4` |
| E3.1 | A verdict for every test unit | opus | complete | E0.G, E2.1, E0.2 | tests | 1 | — | A | `artifacts/epic_3/E3.1_cycle_receipt.md` |
| E3.2 | Challenge DELETE and MERGE; write the delete list | opus | complete | E3.1 | tests | no | — | A | `artifacts/epic_3/E3.2_cycle_receipt.md` |
| E3.G | Operator approves the delete list | operator | complete | E3.2 | tests | no | — | A | `progress.md` Operator replies, 2026-12-01: all 18 |
| E3.3 | Apply ARCHIVE (was DELETE), MERGE, SLOW | opus | complete | E3.G, E1.10 | tests | 1 | gate | A | `artifacts/epic_3/E3.3_cycle_receipt.md` (archived 18 = approved 18; merged 34 of 40 MERGE rows, 6 corrected to KEEP; slow tier 364; root 8890 − 6 − 76 − 97 = 8711, desktop 1789 − 267 = 1522) |
| E3.4 | Rename by function; group root test programs | opus | complete | E3.3 | tests | 1 | — | A | `artifacts/epic_3/E3.4_cycle_receipt.md` (408 map rows; §2 rows 1 (archived excluded) and 2: 297 → 0, 11 → 0; root programs 297 → 16; tests run 8711 = 8711, test-by-test 8877 = 8877; link wall 141.5 → 53.3 s, links 538 → 257) |
| E3.5 | Census tests fail while rows print | sonnet | complete | E3.4 | tests | 1 | — | A | `artifacts/epic_3/E3.5_cycle_receipt.md` (2 tests; seeded row fails, 0 rows passes) |
| E3.6 | Test inventory and its check | opus | complete | E3.5 | tests | no | gate | A | `artifacts/epic_3/E3.6_cycle_receipt.md` (1340 rows = 1340 units; check exits 0, unlisted file exits 1; stage `test-inventory` in quick set; PR `changes` job; AGENTS.md rule) |
| E3.MC | Epic 3 merge check | opus | complete | E3.6, C1, C2 | tests | all | — | A | `artifacts/epic_3/E3.MC_cycle_receipt.md` (root 8711 passed / 0 failed / 166 ignored; desktop 1522 / 0 / 271; frontend 230/230; `verify.sh --quick` PASS 38; 0 `test result: FAILED`; root build + run 947.7 s, desktop 925.4 s) |
| E4.1 | Guard becomes a ratchet | opus | complete | E3.MC, E1.MC | guard | no | gate | B | `artifacts/epic_4/E4.1_cycle_receipt.md` / `a54dfe297b` (floor 258 / 16 / 226 / 2748 / 165 = 3413 in `scripts/package_name_guard_baseline.json`; verify stage `package-name-guard` + PR check step) |
| E4.2 | Code and tests stop reading package files | opus | complete | E4.1 | guard | 1 | — | B | `artifacts/epic_4/E4.2_cycle_receipt.md` / `f12a9863a4` (path reads 165 → 83 → 0; floor 258 / 3 / 205 / 2714 / 0; legacy notes label listed, retire in 0.46) |
| E4.3 | Rename what the guard finds | opus | complete | E4.2 | guard | 1 | — | B | `artifacts/epic_4/E4.3_cycle_receipt.md` (wave 1: 3180 → 1904; r8 wave 2: 1904 → 675; r9 wave 3: 675 → 0, floor 0 / 0 / 0 / 0 / 0; root 8711, desktop 1522, frontend 230/230, verify --quick 37 passed) |
| E4.4 | Move the 34 folders; docs link check | opus | complete | E4.3 | guard | no | gate | B | `artifacts/epic_4/E4.4_cycle_receipt.md` / `3ba267ca5b` (folders 34 → 0; pointer at `docs/stc/current-release.json`; doc links 15 → 0, `scripts/check_doc_links.py` in verify; package audit 3000 → 0; verify --quick 39 passed; discovered E4.4a) |
| E4.4a | Code comments name the moved folders (discovered by E4.4) | sonnet | complete | E4.4 | guard | all | — | B | `artifacts/epic_4/E4.4a_cycle_receipt.md` (comment-path lines 326 → 0; guard 0; root 6883, desktop 1522, frontend 230 files green) |
| E4.5 | Fix the rule source | sonnet | complete | E4.4 | guard | no | — | B | `artifacts/epic_4/E4.5_cycle_receipt.md` (acceptance grep 7 → 0; stale local skill replaced by pointer to global chassis and overlay) |
| E4.MC | Epic 4 merge check | opus | complete | E4.5, E4.4a | guard | all | — | B | `artifacts/epic_4/E4.MC_cycle_receipt.md` (guard 0, folders 0, links 0; root --workspace 8711, desktop 1522, frontend 230/230, verify --quick 39 passed; 0 FAILED lines; guard lane swept) |
| E5.1 | Final acceptance, retrospective, sweep | opus | complete | E4.MC | main | all | — | B | `artifacts/epic_5/E5.1_cycle_receipt.md` |
| E5.2 | Release notes, pointer, architecture docs | opus | complete | E5.1 | main | no | — | B | `artifacts/epic_5/E5.2_cycle_receipt.md` (sentinel 1 → 0; resolver prints the notes path; validator ok; truth-up rc 0 after 1 fail, 0 docs mapped → hand-mapped 9 docs) |
| E5.3 | Graphify, PR, merge, watch the publish | sonnet | complete | E5.2 | main | no | — | B | `artifacts/epic_5/E5.3_cycle_receipt.md` (graphify exit 1 no graph in tree, receipt filed; PR #432 merged by the lead as `5041141e96`; `Publish tester release` run 47098845211 green on linux, macos, windows; release `alpha-v0.44.172-5041141e`) |

Counts: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'` → 38 (35 at authoring; E1.9 and E1.10 discovered by E0.4; E4.4a by E4.4).
Not complete: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ && $5 !~ /^ complete *$/' kanban.md | awk 'END{print NR}'`.
