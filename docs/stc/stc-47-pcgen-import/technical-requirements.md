---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: technical-requirements
date: 2026-12-06
status: authored, not launched
---

# STC-47 Technical Requirements

Every command runs from the repo root of `.worktrees/tranche-47` at `b7de7a56a5`, unless the row says otherwise. The
PCGen checkout is named only as `$PCGEN_CORPUS_ROOT` (data) and `$PCGEN_REPO_DIR` (repo root). Card IDs, lanes and
tiers are in `kanban.md` and `epic-breakdown.md`; DoD rows are `scope-draft.md §4`; each row's gate command is in
`acceptance-and-verification.md`.

## §1 Prerequisites (C0 runs each check and pastes the output)

| ID | Prerequisite | Check | State 2026-12-06 |
|---|---|---|---|
| P-1 | STC-46's Run 0 is in `develop` (`decisions.md §1.8`) | `git merge-base --is-ancestor 1d418a5b46 origin/develop; echo $?` → 0 | **met**: exit 0 (`1d418a5b46` is STC-46's E0.MC commit, `../stc-46-rule-packs/kanban.md`) |
| P-2 | `tranche-47` is on origin and holds `origin/develop` | `git ls-remote --heads origin tranche-47 \| awk 'END{print NR}'` → 1; `git merge-base --is-ancestor origin/develop origin/tranche-47; echo $?` → 0 | **met**: origin `tranche-47` is `b7de7a56a5`; `origin/develop` `354fa5e310` is its ancestor (exit 0) |
| P-3 | The PCGen oracle is present and on its pin | `bash scripts/fetch-pcgen-oracle.sh --check; echo $?` → 0 and `OK <sha>`, where `<sha>` is `PCGEN_ORACLE_SHA` in `scripts/pcgen-oracle-pin.env`; `bash scripts/verify.sh --local --only preflight-oracle` green | **met** for the check: exit 0, `OK 7f818006e3…` (the pin's SHA, upstream date 2026-06-17). The verify stage is run at C0 |
| P-4 | The oracle resolves on a test guest | one run through the door: `scripts/run_tests.sh -- bash scripts/verify.sh --local --only preflight-oracle`, and read which lane it took | **open**: not run (this file was written read-only). The door runs `scripts/fetch-pcgen-oracle.sh --quiet` on the guest and hides its errors, so an oracle test can fail on a guest for a fetch reason. If it fails, every oracle test is local-only (§4) |
| P-5 | The test door exists | `test -x scripts/run_tests.sh && echo ok`; `scripts/run_tests.sh --usage` | **met**: present and executable. `--usage` not run |
| P-6 | The test lanes answer | `scripts/run_tests.sh -- true`, then read the lane it chose; `test -f ~/.config/codex/test-guests.env && echo ok` | guest list file present; guests not probed. Checked at C0. A guest that does not answer does not hold launch (§4) |
| P-7 | Disk ≥ 24 G free | `df -h / \| tail -1` | **met**: 1.2 T free of 1.5 T (23 % used) |
| P-8 | Cargo slots: at most 3 cargo processes on the box, shared with STC-46 (D-20) | `pgrep -x cargo \| awk 'END{print NR}'` < 3; `awk '/MAX_CARGO=/' scripts/run_tests.sh` names 3; `awk '/^jobs/' .cargo/config.toml` → `jobs = 6` | **met**: 0 processes at read time; the door's default is 3; `jobs = 6` |
| P-9 | No other writer | `git worktree list`; `git status --porcelain \| awk 'END{print NR}'` → 0 in the lead's tree; `git worktree list \| awk '/stc47-/' \| awk 'END{print NR}'` → 0 before C0 makes lane trees | **met**: 11 worktrees in all; 0 named `stc47-`; the lead's tree is clean (0 lines). The `stc-47-intake` tree is live; DoD row 12 removes it at closure |
| P-10 | `gh` is logged in | `gh auth status` | **met**: logged in |
| P-11 | The operator's go | a reply in `progress.md ## Operator replies` (`scope-draft.md §7`) | **open**: the operator instructed the package be built, and answered Q-1 to Q-5 (`decisions.md §7`); neither is the go |
| P-12 | STC-46's shared list names `apps/desktop/src-tauri/src/print/**` and `apps/desktop/scripts/ui-smoke/spec.json`, or the operator rules (`decisions.md §8.4`) | `git show origin/tranche-46:docs/stc/stc-46-rule-packs/epic-breakdown.md \| awk '/print\/\*\*\|spec\.json/' \| awk 'END{print NR}'` ≥ 1, or the ruling in `progress.md` | **open**: prints 0 at `origin/tranche-46` `e3b1a6243a` |
| P-13 | STC-46's branch writes no file under `data/` | `git diff --name-only origin/develop...origin/tranche-46 \| awk '/^data\//{n++} END{print n+0, NR}'` → `0 <paths>` | **met**: `0 198` at `origin/tranche-46` `e3b1a6243a` (0 of 198 changed paths). `scope-draft.md §2` measured 185 paths at `dcaff8e28b`; the branch has moved. C0 and every merge check run it again |
| P-14 | The tools the cards call exist | `ls scripts/wait_for.py scripts/files_you_own.py scripts/name_term_guard.py scripts/package_name_guard.py scripts/test_inventory.py` | **met**: all 5 present. `name_term_guard.py` and `files_you_own.py` are STC-46's; STC-47 reads them only |
| P-15 | The local samples, for DoD rows 2 and 3 | `find "$CODEX_SAMPLE_DIR" -name '*.pcg' \| awk 'END{print NR}'` → 38 | **open**: `CODEX_SAMPLE_DIR` is not set in the shell this file was checked from. Needed before E4.MC, not at launch. Unset fails the gate; it never passes it |
| P-16 | The graph is current | `ls -l graphify-out/graph.json` in the main checkout | file dated 2026-12-03. Checked at C0 |

## §2 Normative requirements

Each requirement names the DoD row (`scope-draft.md §4`) it serves and the cards that must meet it. "Every card"
means the 58 cards of `kanban.md`; "every code card" leaves out C0, E0.P, E7.2, E7.3 and E7.4.

| ID | Requirement | DoD row | Cards |
|---|---|---|---|
| R-1 | An imported character prints the number PCGen prints for every compared value, or a `ruled` row stands for it. The committed difference count is 0, and at the same commit both comparison tests pass | 1 | E0.3, E4.7, E4.8, E4.9, E4.13, E4.13a – E4.13q, E4.MC |
| R-2 | The comparison reads every printed value but the shapes its own "Does not cover" list names. Only E0.4 may raise the committed count; its receipt gives the old and the new count with the command (D-10) | 1 | E0.4, E0.3 |
| R-3 | Every row of the difference table has an owner that is a card of this board. A card reads its population from E0.3's file, never from the moved card text (D-8, D-9) | 1 | E0.3, every E4.13 card |
| R-4 | A `ruled` row exists only for Q-E1.7-2, -4, -6, -8, -9 and -10. Its `why` cell is `ruled`; its decision cell names the Q id and its section of `decisions.md §2` (D-11) | 1 | E4.13n5 |
| R-5 | The count of traits the test set names that our data lacks is committed, each with its source book and whether we hold that book. A trait from a book we do not hold gets no record (D-6) | 1 | E0.2 |
| R-6 | No import of a file of the named sets ends in "Import failed". What the engine refuses is left out and listed under "Import Errors", one line per thing (D-12) | 2, 3 | E4.1, E4.2, E4.3, E4.4, E4.13l1, E4.13l2, E5.4, E4.MC |
| R-7 | A report leaves the app only after the user approves it, through `send_report`. A build with no key says so and sends nothing | 3 | E4.5 |
| R-8 | Languages, biography and notes land in `bio.json`'s own fields. No "Languages" or "Biography" custom feat is made | 4 | E4.6 |
| R-9 | A new Pathfinder book enters our data only through the book path, with a licence classification. The book census is committed with its per-book counts | 5 | E4.10, E4.11 |
| R-10 | A one-record exception writes its row in `docs/governance/ogl-pi-blacklist.md` and has its own test. The starter character keeps its name: the operator ruled Q-1 "Keep the name" (`decisions.md §7.1`; D-4 overruled); the name stands only in the files of D-24. The Chance Savior record is our own words: the name and +2 initiative. An unclear licence status is `blocked-escalated` (D-5) | 6, 1 | E4.12, E4.13n4 |
| R-11 | A monster race is a race and its racial hit dice are class levels, by one generic path (D-3). The known count of a tabled caster is policed. A host-granted caster prints its spell rows | 7 | E0.1, E5.1, E5.2, E5.3, E5.4, E5.MC |
| R-12 | Every Starfinder pick the census names is offered, saved and changeable. The backend refuses skill ranks over the level's maximum; the user interface alone is not the control. `GAP_CARDS` holds no line (D-16) | 8 | E6.4a, E6.4b, E6.5, E6.MC |
| R-13 | A drone companion file imports onto its mechanic. With no mechanic to take it, the drone is a line under "Import Errors" (D-7) | 2 | E6.4a, E4.13l2 |
| R-14 | A character saved by any earlier version loads. A card that changes a saved shape adds a test that loads a file written before the change, and a new-save round trip | 10 | E4.13n2, E4.13l2, E6.4a, E6.4b, E6.5 |
| R-15 | Every rules number on the sheet tab and the printed sheet is an engine explanation row. No rules number is derived in TypeScript or a print block. A die in a formula is printed, never rolled | 1, 7, 10 | E4.13b, E4.13c, E4.13d, E4.13h, E4.13k, E4.13n1, E4.13q, E5.3 |
| R-16 | The upgrade path is unchanged: the six legacy wire values are still listed and still accepted. Every live retirement note outside `docs/stc/` and `docs/retro/` says 0.48. Every version surface says 0.47.0. `docs/stc/current-release.json` never goes back to 0.46 (D-18, D-19) | 9 | C1, E7.2 |
| R-17 | Nothing that exists breaks: `scripts/verify.sh --release` is green and every `test result: FAILED` line is attributed to its suite by name; the UI smoke rows this package adds pass; `linux-build-check` is green on the pull request | 10 | E0.MC, E4.MC, E5.MC, E6.MC, E7.1, E7.5 |
| R-18 | No added line holds a guarded name or a token shape (D-17). No new file, test, function, type, string, fixture or script names a package or reads a path under `docs/stc/`. A new test is named by what it guards and adds its row to `docs/testing/test-inventory.tsv` | 11 | every code card; the gate runs at E0.MC, E4.MC, E5.MC, E6.MC, E7.1 |
| R-19 | The PCGen checkout is read only through `$PCGEN_CORPUS_ROOT` and `$PCGEN_REPO_DIR`, at the pin. No PCGen data text and no local sample file name enters a commit, a receipt or a retro event; a receipt gives counts, kinds and field names only (D-13) | 1, 11 | every card |
| R-20 | STC-47 never writes `src/saved_character/mod.rs`, `apps/desktop/src/characterHub/LandingScreen.tsx`, `README.md`, `crates/codex-pack/**`, `crates/formula-sheet/**` or `docs/packs/**`, and never edits STC-46's `scripts/name_term_guard.py`, `scripts/name_term_hashes.txt` or `scripts/files_you_own.py`. A shared file follows its rule in `decisions.md §8.2` | 10, 13 | every card; C0 checks the list, every merge check checks the diff |
| R-21 | One writer per tree. A lane is one worktree `.worktrees/stc47-<lane>` on branch `stc47/<lane>` from the pushed `origin/tranche-47`, with its own `CARGO_TARGET_DIR` `$HOME/cargo-target/stc47-<lane>`, never under `/tmp`, never shared, never the release check's. No `git stash`, no `git add -A`, no force-push | 13 | every card |
| R-22 | A card holds its tokens for the whole card; the `diff` and `sfcensus` tokens are held for the fold step only, by one `sonnet` agent (`decisions.md §5.5`, `§5.6`) | 1, 8 | every card that holds a token; the fold step |
| R-23 | Every `agent()` call sets `model` on the same line. Haiku does housekeeping only: never a wait on a long run, never a verify (`decisions.md §5.4`) | 13 | C0 (the script), E0.P |
| R-24 | Every test command goes through `scripts/run_tests.sh`, except the local-only runs of §4. A filter that matches 0 tests is a fail. The root workspace and `apps/desktop/src-tauri` are run separately | 10 | every code card |
| R-25 | Every figure in a receipt carries its command and denominator, counted with `awk`. A figure that moves a baseline has two implementations that agree. A receipt states what its proof does not cover | 13 | every card |
| R-26 | The closure sweep leaves no `stc47/*` branch, local or remote, no `stc47-` worktree, and no `stc-47-intake` branch or worktree. Graphify runs last, on a clean tree equal to `origin/tranche-47`, and its receipt names the commit (D-23) | 12 | E7.1, E7.4 |
| R-27 | Done is every DoD row holding on `tranche-47` and every card `complete`. A filed blocker, `partial`, `declined` or `blocked-escalated` is not `complete` | 13 | E7.1, E7.5 |

## §3 Out of scope

`scope-draft.md §5`. In short: the 121 first-party Pathfinder books we lack (STC-48 item 2); removing the legacy wire
values (STC-48 items 1 and 3); other publishers' books (their own repo, as add-on packs); monster classes, kit
classes and monster races past the ones in `scope-draft.md §3` (a later package, sized by E0.1's count); the
Pathfinder folder move (STC-46 deferral L-2); rule packs (STC-46); Pack B's choice gaps (Pack B's repo). Also not
here: any edit to the files of R-20; history rewrite; a cargo limit above 3 (D-20).

## §4 Test lanes

Fast lanes: `test-01` and `test-02`, each 4 vCPU and 16 GiB, one holder per guest. Local lanes under the 3-cargo
limit are always valid. Every test command goes through `scripts/run_tests.sh -- <command>`. The door tries the guests
in order, skips one that is held or does not answer within 25 s, and runs local when both are busy or down. It never
waits for a guest. A local run waits only while 3 or more cargo processes run (poll 60 s, up to 2400 s), then exits 75
"nothing was run".

The 3 is box-wide and shared with STC-46. At most 5 test runs at once: 2 on the guests and 3 local. One guest run is
one command; do not chain two cargo commands in one guest run. Do not pass `-j` or `CARGO_BUILD_JOBS`.

These run local only, never on a guest:

- `scripts/verify.sh --release` (it uses the release check's own tree and build folder; no agent points
  `CARGO_TARGET_DIR` there or prunes it);
- anything that reads `$CODEX_SAMPLE_DIR` or the operator's own file;
- a run that must keep a `PCG_PARITY_OUT` folder (the fold step);
- a PCGen re-export through `$PCGEN_REPO_DIR`;
- any oracle test, if P-4 fails.

A guest is disposable. It holds no lab credential and cannot reach the LAN. It is reset only by the door's `--clean`,
which uses the webhook and is for merge checks only. A guest lock older than 4 hours is reported, not taken; a human
removes it.

Disk: `df -h /` shows 24 G or more free before a build and between dispatches; below that, stop and report. A lane
deletes its build folder at the end. `ld terminated with signal 7 [Bus error]` and "couldn't create a temp dir" are a
full disk, not a compiler fault.
