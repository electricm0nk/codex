---
canonical: true
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
target_version: 0.46.0
date: 2026-12-05
board: local-file ./kanban.md
status: closed 2026-12-10 (PR #440 merged as 9eb6b6cbec; launched 2026-12-06)
---

# STC-46 Kanban

One row per card of `epic-breakdown.md`. The dispatched agent that closes a card edits that card's row in its own
closing commit; a row moves to `complete` only with its receipt path and commit SHA in the last column.

**Status vocabulary:** `todo` · `in-progress` · `complete` · `partial` (blocks closure) · `blocked-escalated` (an
operator ruling is needed; pauses the card and its dependants; blocks closure) · `declined` (premise refuted or a
dependency is not complete; re-dispatched after the lead's correction).

**Run** `0` clears the way for STC-47 (`epic-breakdown.md §0`).

**Column order is load-bearing:** the closure scan reads ID as awk field `$2`, Tier as `$4`, Status as `$5`.
**`Depends on` is load-bearing:** the script dispatches a card only when every dependency is `complete`.
**Tier** is the `model` the script sets (`fable`, `opus`, `sonnet`); `lead` is never dispatched as work.
**Cargo:** `no`, `1` (one slot), or `all` (all three slots). **Gate:** the tokens the card holds, of `gate`
(`scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**`), `landing` (`LandingScreen.tsx`),
`save` (`src/saved_character/mod.rs`), `readme` (`README.md`); `—` = none.

| ID | Card | Tier | Status | Depends on | Lane | Cargo | Gate | Run | Receipt / SHA |
|---|---|---|---|---|---|---|---|---|---|
| C0 | Launch: pre-launch list, placeholder gate, the run script | lead | complete | — | main | no | — | 0 | `artifacts/cycle_0/C0_cycle_receipt.md` / `f4d0a9a817` |
| C1 | Version 0.46.0 on every surface, the pointer, interim notes | sonnet | complete | C0 | main | 1 | gate | 0 | `artifacts/cycle_0/C1_cycle_receipt.md` / (this commit) |
| E0.1 | The name guard (hashed words) and its verify stage | opus | complete | C1 | main | no | gate | 0 | `artifacts/epic_0/E0.1_cycle_receipt.md` / `38ad1246ea` |
| E0.2 | Pack A shape census (kinds and fields, counts only) | sonnet | complete | C0 | rules | no | — | A | `artifacts/epic_0/E0.2_cycle_receipt.md` |
| E0.4 | The `packs-full` verify stage and the PR check | opus | complete | E0.1, E2.1 | main | 1 | gate | 0 | `artifacts/epic_0/E0.4_cycle_receipt.md` / `d12f4da26f` |
| E0.3 | Baseline: one full verify and the three systems' print goldens | sonnet | complete | C1, E0.1, E0.4 | main | all | gate | 0 | `artifacts/epic_0/E0.3_cycle_receipt.md` / (this commit) |
| E0.MC | Merge check E0; closes Run 0; the Run 0 PR if Q-7 is yes | fable | complete | E0.3 | main | 1 | — | 0 | `artifacts/epic_0/E0.MC_cycle_receipt.md` / `1d418a5b46`; operator ruling (a) 2026-12-06 |
| E0.5 | The closure listing passes the name guard before it is written | sonnet | complete | E0.MC | main | no | — | A | `artifacts/epic_0/E0.5_cycle_receipt.md` |
| E0.P | Run plan with measured projections | opus | complete | E0.2, E0.MC | main | no | — | A | `artifacts/epic_0/E0.P_cycle_receipt.md` / (this commit) |
| E0.6 | A push holding a guarded word or a key shape is refused before it leaves the box | sonnet | complete | E0.5 | main | no | — | A | `artifacts/epic_0/E0.6_cycle_receipt.md` |
| E0.7 | A returned receipt with a gap that names no card, or a write outside its closure list, is refused | sonnet | complete | E4.MC | main | no | — | C | `artifacts/epic_0/E0.7_cycle_receipt.md` / `5fb77daf97` |
| E0.8 | A cargo command at the limit waits or is refused | sonnet | complete | E0.6 | main | no | — | C | `artifacts/epic_0/E0.8_cycle_receipt.md` / `429a3faf19` (SHA added by the lead, 2026-12-09) |
| E0.9 | The door resets a guest that is out of disk | sonnet | complete | E0.6 | main | no | — | C | `artifacts/epic_0/E0.9_cycle_receipt.md` / `0004e3b8e0` (SHA added by the lead, 2026-12-09) |
| E0.10 | The return check passes a card that wrote only the files its card names | sonnet | complete | E0.7 | main | no | — | C | `artifacts/epic_0/E0.10_cycle_receipt.md` / `ef03eb864b` |
| E1.1 | Manifest and record schemas, rules 1.0 | opus | complete | E0.P | rules | no | — | A | `artifacts/epic_1/E1.1_cycle_receipt.md` |
| E1.2 | Formula grammar | opus | complete | E1.1 | rules | no | — | A | `artifacts/epic_1/E1.2_cycle_receipt.md` |
| E1.3 | Build-step schema and the screen pieces | opus | complete | E1.1 | rules | no | — | A | `artifacts/epic_1/E1.3_cycle_receipt.md` |
| E1.4 | Sheet layout schema | opus | complete | E1.1 | rules | no | — | A | `artifacts/epic_1/E1.4_cycle_receipt.md` |
| E1.5 | The invented example pack | opus | complete | E1.2, E1.3, E1.4 | rules | no | — | A | `artifacts/epic_1/E1.5_cycle_receipt.md` |
| E1.6 | The docs: README, versions, safety, AI start here | opus | complete | E1.5 | rules | no | — | A | `artifacts/epic_1/E1.6_cycle_receipt.md` |
| E1.7 | The README's Rule packs section | sonnet | complete | E1.6 | rules | no | readme | A | `artifacts/epic_1/E1.7_cycle_receipt.md` |
| E1.MC | Merge check E1 | fable | complete | E1.7, E2.7 | rules | no | — | A | `artifacts/epic_1/E1.MC_cycle_receipt.md` / `60d94f68c8`; operator ruling (a) 2026-12-06; E2.7's probe 0 `NO` of 39 |
| E2.1 | Read the pack file; safety checks; SHA list | opus | complete | C0 | checker | 1 | — | 0 | `artifacts/epic_2/E2.1_cycle_receipt.md` / `b8b7641e3e` |
| E2.2 | Manifest and the version rule | opus | complete | E2.1, E1.1 | checker | 1 | — | A | `artifacts/epic_2/E2.2_cycle_receipt.md` / `b2b0435df0` |
| E2.3 | Records against the schema | opus | complete | E2.2 | checker | 1 | — | A | `artifacts/epic_2/E2.3_cycle_receipt.md` / `f0b438d0d2` |
| E2.4 | Links between records | opus | complete | E2.3, E1.4 | checker | 1 | — | A | `artifacts/epic_2/E2.4_cycle_receipt.md` / `dbeff55585` |
| E2.5 | Errors that say how to fix | opus | complete | E2.4 | checker | 1 | — | A | `artifacts/epic_2/E2.5_cycle_receipt.md` / `02671dcaff` |
| E2.6 | The binary and its install line | opus | complete | E2.5, E1.5 | checker | 1 | — | A | `artifacts/epic_2/E2.6_cycle_receipt.md` / `20363d3621` |
| E2.7 | The checker holds the 15 doc rules it lets through | opus | complete | E2.6 | checker | 1 | — | A | `artifacts/epic_2/E2.7_cycle_receipt.md` / `173847cf45` |
| E2.8 | The checker refuses a die in an effect's `when` | opus | complete | E2.MC | checker | 1 | — | B | `artifacts/epic_2/E2.8_cycle_receipt.md` / `ee939b858a` |
| E2.9 | The checker reads prose that opens with a scheme word as prose, not a web address | opus | complete | E2.MC | checker | 1 | — | B | `artifacts/epic_2/E2.9_cycle_receipt.md` / `a301e0491d` |
| E2.10 | The checker refuses a die where the engine computes a number | opus | complete | E2.MC | checker | 1 | — | C | `artifacts/epic_2/E2.10_cycle_receipt.md` / `071495d4b4` |
| E2.11 | The checker's die refusal is tested for a `by_choice` formula, a die alone and a second record kind | sonnet | complete | E2.10 | checker | 1 | — | C | `artifacts/epic_2/E2.11_cycle_receipt.md` / `1b4cb77262` |
| E2.MC | Merge check E2; closes Run A | fable | complete | E2.6, E2.7, E0.6, E1.MC | checker | all | — | A | `artifacts/epic_2/E2.MC_cycle_receipt.md` / `307e94f939` |
| E3.1 | Formulas | opus | complete | E2.MC | engine | 1 | — | B | `artifacts/epic_3/E3.1_cycle_receipt.md` / `8d1734da14` |
| E3.2 | Effects | opus | complete | E3.1 | engine | 1 | — | B | `artifacts/epic_3/E3.2_cycle_receipt.md` / `68c9c36be5` |
| E3.3 | Tracks | opus | complete | E3.1 | engine | 1 | — | B | `artifacts/epic_3/E3.3_cycle_receipt.md` / `9c490c878a` |
| E3.4 | Gear and slots | opus | complete | E3.2 | engine | 1 | — | B | `artifacts/epic_3/E3.4_cycle_receipt.md` / `a6b2b765c2` |
| E3.5 | Explanation rows for a whole pack | opus | complete | E3.3, E3.4, E4.1 | engine | 1 | — | B | `artifacts/epic_3/E3.5_cycle_receipt.md` / `cb348d8f74` (Pack A half: 11 of 11 compute on Pack A `5dd72b0fc782`, attempt 3) |
| E3.6 | A row's parts account for its value under a cap, a minimum or two sets | opus | complete | E3.MC | engine | 1 | — | C | `artifacts/epic_3/E3.6_cycle_receipt.md` / `55962d2133` + (this commit); cap probe 0 `NO` of 3 |
| E3.7 | A row's bound parts are tested where a cap and a minimum both bind, under a `when`, with `highest`, with equal sets and with a formula bound | sonnet | complete | E3.6 | engine | 1 | — | C | `artifacts/epic_3/E3.7_cycle_receipt.md` / `1b96d935ad`; 20 passed of 20 `rows_` cases (+5) |
| E3.MC | Merge check E3 | fable | complete | E3.5 | engine | all | — | B | `artifacts/epic_3/E3.MC_cycle_receipt.md` / (this commit); full verify 53 of 53 at `47aab7f89a`; discovered E0.8, E0.9, E2.10, E3.6 |
| E4.1 | Pack A: fields to rules 1.0; maker and licence | opus | complete | E2.MC | packa | 1 | — | B | `artifacts/epic_4/E4.1_cycle_receipt.md` / Pack A `5dd72b0fc782` |
| E4.2 | Pack A: the sheet layout | opus | complete | E4.1 | packa | 1 | — | B | `artifacts/epic_4/E4.2_cycle_receipt.md` / Pack A `125fe6a53698` |
| E4.3 | Pack A: shared checker; release v0.2.0 | sonnet | complete | E4.2 | packa | 1 | — | B | `artifacts/epic_4/E4.3_cycle_receipt.md` / Pack A `9714c6ed2af1` |
| E4.MC | Merge check E4 | fable | complete | E4.3 | packa | 1 | — | B | `artifacts/epic_4/E4.MC_cycle_receipt.md` / (this commit); Pack A `v0.2.0` `9714c6ed2af1` read only |
| E4.4 | Pack A: the text-kept effects that target a value the engine computes | opus | complete | E4.MC | packa | 1 | — | C | `artifacts/epic_4/E4.4_cycle_receipt.md` / `802e56cbcf` + (this commit); 22 of 25 out of reach, 1 written as a rules 1.0 `add`, 2 in reach kept text; Pack A `pack-rules-1` `8a31c1ad2e52` = tag **`v0.2.1`** (one `.codexpack` asset): **E6.5 pulls `v0.2.1`** |
| E5.1 | The pack store | opus | complete | E2.MC | import | 1 | — | B | `artifacts/epic_5/E5.1_cycle_receipt.md` / `8b6aa43bf5` |
| E5.2 | Upload one file | opus | complete | E5.1 | import | 1 | — | B | `artifacts/epic_5/E5.2_cycle_receipt.md` / `99543cf820` |
| E5.3 | The GitHub source | opus | complete | E5.4 | import | 1 | — | B | `artifacts/epic_5/E5.3_cycle_receipt.md` / `3a3f7750e9` |
| E5.4 | The key in the system's key store | opus | complete | E5.1 | import | 1 | — | B | `artifacts/epic_5/E5.4_cycle_receipt.md` / `07642d8186` |
| E5.5 | The pack screen | opus | complete | E5.2, E5.3 | import | no | — | B | `artifacts/epic_5/E5.5_cycle_receipt.md` / `08ff4f4961` |
| E5.6 | The landing screen lists packs | sonnet | complete | E5.5 | import | no | landing | B | `artifacts/epic_5/E5.6_cycle_receipt.md` / `af90d55f98` (SHA added by E7.1, 2026-12-09) |
| E5.MC | Merge check E5 | fable | complete | E5.6 | import | all | — | B | `artifacts/epic_5/E5.MC_cycle_receipt.md` / `d44189ba90`; discovered E5.7, E5.8, E5.9, E5.10 |
| E5.7 | The pack key and the pull are tested on macOS and Windows | opus | complete | E5.MC | import | 1 | gate | C | `artifacts/epic_5/E5.7_cycle_receipt.md` / `6a0c49dafb`, `f4fb68c591`; run 47944925437; discovered E5.11 |
| E5.8 | A pack is added from GitHub with a key, and removed, on the real screen | opus | complete | E5.MC, E4.MC | import | 1 | — | C | `artifacts/epic_5/E5.8_cycle_receipt.md` / `78888fc488` (SHA added by E6.MC, 2026-12-09: the commit that added the receipt); 5 of 5 screen checks, real pull 1 passed with 1 pack stored |
| E5.9 | The rule-set id type is read from the tiles | sonnet | complete | E5.MC | import | no | landing | C | `artifacts/epic_5/E5.9_cycle_receipt.md` / `80d3fd4df7` (SHA added by the lead, 2026-12-09); awk 1 -> 0 lines; typecheck clean; 234/234 frontend files |
| E5.10 | The smoke runner's launch does not fail while the app is alive | opus | complete | E5.MC | import | 1 | — | C | `artifacts/epic_5/E5.10_cycle_receipt.md` / `86c0d7c8ee`; stand-in late-title test RED->GREEN; landing-render 3 of 3 after touch main.rs; failed launch leaves 0 app processes |
| E5.11 | The desktop test targets build on Windows | sonnet | complete | E5.7 | import | 1 | gate | C | `artifacts/epic_5/E5.11_cycle_receipt.md` / `35cb05fa2f`; run 48299122656 |
| E6.1 | The adapter and the save | opus | complete | E3.MC, E5.MC | character | 1 | save | C | `artifacts/epic_6/E6.1_cycle_receipt.md` / `7db4d2359a` + `14acf52d88`; desktop full 1604 passed 0 failed on test-02 |
| E6.2 | The build screens | opus | complete | E6.1, E5.10 | character | no | — | C | `artifacts/epic_6/E6.2_cycle_receipt.md` / `b73ddbec8f` + `e6a860a8b3`; smoke `pack-build-example-character-through-every-step` 1/1 green (local); desktop full 1607 passed 0 failed on test-01; frontend 236/236 |
| E6.3 | The sheet tab | opus | complete | E6.1, E3.6 | character | no | — | C | `artifacts/epic_6/E6.3_cycle_receipt.md` / `0cc8031435`; frontend 234/234 files passed on test-02; discovered E6.6 |
| E6.4 | The print | opus | complete | E6.3 | character | 1 | — | C | `artifacts/epic_6/E6.4_cycle_receipt.md` / `69a429ae15` + `e0ad9f9e18`; desktop full 1606 passed 0 failed + 30 print goldens (incl. ignored) on test-01 |
| E6.5 | End to end with Pack A, local and in CI | opus | complete | E6.2, E6.4, E4.MC, E6.6 | character | 1 | gate | C | `artifacts/epic_6/E6.5_cycle_receipt.md` / `d1d312f143`; Pack A `v0.2.1` pulled, 7 of 7 steps, printed, 154 PDF numbers checked; local 1 passed; CI run 48313450689 1 passed (push, no PR); secrets unset -> FAILED (R-12); desktop full 1608 passed 0 failed (test-01) |
| E6.6 | The sheet tab on the pack character's screen | opus | complete | E6.2, E6.3 | character | 1 | — | C | `artifacts/epic_6/E6.6_cycle_receipt.md` / `b9f49ef1b0`; `pack_sheet_inputs` + the Sheet on the saved screen; Rust RED `E0425 sheet_inputs` -> `30 passed` (test-01); smoke 1/1 green (local, Stamina part quoted); desktop full 1608 passed 0 failed (test-01); frontend 236/236 |
| E6.MC | Merge check E6; R-13 against the baseline | fable | complete | E6.5, E6.6, E0.7, E0.8, E0.9, E2.10, E3.6, E4.4, E5.7, E5.8, E5.9, E5.10, E5.11, E2.11, E3.7, E0.10 | character | all | — | C | `artifacts/epic_6/E6.MC_cycle_receipt.md` / `1ef6c8e958` + `b4fe8c9c07`; full verify on test-01 at `d4face9b3e`: 52 PASS of 53, `frontend-test` red once (235/236, one file, not reproduced: 236/236 twice after); 30 of 30 print goldens; discovered E6.7, E6.8 |
| E6.7 | The pack character's screen prints the sheet (found by E6.MC) | opus | complete | E6.MC | character | 1 | — | C | `artifacts/epic_6/E6.7_cycle_receipt.md` / `bd783a23b3`; Save PDF and Print on the saved screen through `pack_print` with the paper choice; smoke `pack-print-example-character-save-pdf` 1/1 green (local), the PDF 2 pages with the foot line on 2 of 2; frontend 237/237 (local); audits clean |
| E6.8 | A saved pack character opens again (found by E6.MC) | opus | complete | E6.7 | character | 1 | — | C | `artifacts/epic_6/E6.8_cycle_receipt.md` / `0837bf9f6f`; `pack_list_characters` + the Saved characters list on the pack's build screen, Open through `pack_load_character` onto the saved screen (sheet, print controls, warning rows); smoke `pack-reopen-example-character-from-the-list` 2/2 green with E6.7's row (local; Stamina `(Grit + Wits) / 2, round up: 4` read after reopen, Save PDF from it 39259 bytes); desktop 1609 passed 0 failed (test-02); frontend 238/238 (local); audits clean |
| E7.1 | Final scan, retrospective, sweep | fable | complete | E6.MC, E6.7, E6.8 | main | all | — | D | `artifacts/epic_7/E7.1_cycle_receipt.md` / `c7cc90e417` (every cargo start counted), `64c2f931da` (the return check), `0d367a4301` (the frontend test runner) and the commit that carries the receipt; every gate holds (full verify on a guest and the release check: 53 of 53 stages each); the 4 return-check refusals print OK; sweep: 6 trees, 6 branches, 1 remote branch removed |
| E7.2 | Release notes and pointer | sonnet | complete | E7.1 | main | no | — | D | `artifacts/epic_7/E7.2_cycle_receipt.md` / `0654f253cb`; the sentinel count is 0; the resolver prints the notes path |
| E7.3 | Architecture docs | opus | complete | E7.2 | main | no | — | D | `artifacts/epic_7/E7.3_cycle_receipt.md` / `0662967bcc` (the docs) and the commit that carries the receipt; `rule-packs.md` new, 5 pages trued up; the truth-up and claims-critic blocks are in `receipts.md §3` (critic: 1 claim refuted and fixed) |
| E7.4 | Graphify, last | sonnet | complete | E7.3 | main | no | — | D | `artifacts/epic_7/E7.4_cycle_receipt.md` / `ce7600ec50`; gate exit 0, node count 58767 -> 58767 (cluster-only re-clusters the old extraction; 0 nodes for this package's code); block and note in `receipts.md §3` |
| E7.5 | PR, merge, watch the publish | fable | complete | E7.4 | main | no | gate | D | `artifacts/epic_7/E7.5_cycle_receipt.md` / `ed4377d227`; PR #440 merged as `9eb6b6cbec` (9 of 9 checks green); `publish-tester-release.yml` run 180 on `develop` green on linux, windows, macos; build `0.46.180` (row closed by the lead, 2026-12-10, from `gh pr view 440` and `gh run view 48464863651`) |
