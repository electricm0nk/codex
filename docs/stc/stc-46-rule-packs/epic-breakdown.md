---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: epic-breakdown
date: 2026-12-05
status: launched — 73 cards (51 at authoring; E6.7 and E6.8 discovered by E6.MC, 2026-12-09; E5.11 by E5.7, E2.11 and E3.7 by the lead's return check, E0.10 by E2.11; E6.6 discovered by E6.3, 2026-12-07; E0.5 discovered by E0.MC, E0.6 and E2.7 by E1.MC, 2026-12-06; E2.8 by E3.1, E2.9 by E4.1, E5.7, E5.8, E5.9 and E5.10 by E5.MC, E0.7 and E4.4 by E4.MC, E0.8, E0.9, E2.10 and E3.6 by E3.MC, 2026-12-07)
---

# STC-46 Epic Breakdown

## §0 Parallel/serial map

| Epic / card | Parallel? | Tier | Notes |
|---|---|---|---|
| C0, C1, E0.1, E0.4, E0.3, E0.MC | no; serial in that order (they all hold `gate`) | lead, sonnet, opus, opus, sonnet, fable | lane `main`; **Run 0**; E0.4 also waits on E2.1 |
| E2.1 | yes-after-C0, beside C1 – E0.1 | opus | lane `checker`; **Run 0**; needs only D-16 |
| E0.2 | yes-after-C0 | sonnet | lane `rules`; reads Pack A only; may start in Run 0 |
| E0.P | after E0.2, E0.MC | opus | lane `main` |
| E1.1 – E1.7, E1.MC | yes-after-E0.P; serial inside | opus, MC fable | lane `rules`; only `docs/packs/**` and the README (`readme`) |
| E2.2 – E2.6, E2.MC | after E1.1 (E2.2, E2.3), E1.4 (E2.4), E1.5 (E2.6) | opus, MC fable | lane `checker`; `crates/codex-pack/**` |
| E3.1 – E3.5, E3.MC | yes-after-E1.2 and E2.MC; serial inside | opus, MC fable | lane `engine`; `crates/formula-sheet/**` |
| E4.1 – E4.3, E4.MC | yes-after-E2.MC; serial inside | opus, MC fable | lane `packa`; **writes only in `$CODEX_PACK_A_DIR`** (D-4), plus receipts here |
| E5.1 – E5.6, E5.MC | yes-after-E2.MC; serial inside | opus, MC fable | lane `import`; E5.6 holds `landing` |
| E6.1 – E6.5, E6.MC | after E3.MC, E5.MC (E6.5 also E4.MC) | opus, MC fable | lane `character`; E6.1 holds `save`; E6.5 holds `gate` |
| E7.1 – E7.5 | after E6.MC | fable, sonnet, opus, sonnet, fable | lane `main`; E7.5 holds `gate` |

**Runs.** 0: C0, C1, E0.1, E2.1, E0.4, E0.3, E0.MC (every STC-46 edit to a file STC-47 also edits). A: E0.2, E0.P,
E1, E2.2 – E2.MC. B: E3, E4, E5 (three lanes at once). C: E6. D: E7.

**Tokens.** `gate` = `scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**`. `landing` =
`apps/desktop/src/characterHub/LandingScreen.tsx`. `save` = `src/saved_character/mod.rs`. `readme` = `README.md`.

**Cross-bundle.** STC-45 must be merged first (P-1). **Run 0 goes first so STC-47 can start** (operator,
2026-12-05: *"Make sure our epic orders are such that we do work that is blocking stc47 first. When that is cleared
we can start that to run in parallel."*). STC-46 and STC-47 share these files: the version surfaces and
`docs/stc/current-release.json` (C1), `scripts/verify.sh` and `.github/workflows/**` (E0.1, E0.4), and
`docs/testing/test-inventory.tsv` (rows added by both; a rebase keeps both). Run 0 makes every STC-46 edit to the
first two groups. After Run 0, STC-46 holds `gate` again only at E7. Still shared after Run 0: `main.rs` (E5 adds
commands; STC-47's report prompt adds one): the second package to merge rebases the `generate_handler!` list.
STC-46 writes no file under `data/` and no Pathfinder module. STC-47 writes no `save` or `landing` file (its import
plans, `stc-45-abilities-feedback/artifacts/epic_4/scout/`, name neither).

**Added 2026-12-06 at the STC-47 lead's request (STC-47 launched today; its rule is `../stc-47-pcgen-import/decisions.md §8`).**
Also shared, so a write by STC-47 there is not a stop condition of `risks-and-open-questions.md §3`:
- `apps/desktop/src-tauri/src/print/**`: STC-46 adds one pack layout entry (E6.4); STC-47 writes the Pathfinder
  blocks. At the second merge: keep both.
- `apps/desktop/scripts/ui-smoke/spec.json` and its rendered `docs/testing/ui-smoke-inventory.md`: keep both rows;
  render again with `node apps/desktop/scripts/ui-smoke/render-inventory.mjs`; never merge the rendered file by hand.
- **The pointer.** `docs/stc/current-release.json` is set by the package that merges last. If `origin/develop`
  already holds version 0.47 when E7.2 runs, E7.2 does not point it back at this package's notes and the version
  does not go back to 0.46; the lead asks the operator how STC-46's notes ship (E7.2 returns `blocked-escalated`).

## C — package and chores

### C0 — Launch (lead)
Run `workflow-instruction.md §1`; resolve placeholders (§9); write the script; record the run handle.
**Acceptance:** the §1 outputs pasted in `artifacts/cycle_0/C0_cycle_receipt.md`; the §9 grep returns only
(a)/(b) tokens.

### C1 — Version, pointer and interim notes (`gate`)
Set `0.46.0` in `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json`,
`apps/desktop/src-tauri/Cargo.toml` and the lock files those change; in the same commit, every other version surface
STC-45's C4 found: the publish stamp in `.github/workflows/publish-tester-release.yml`, the anchor in
`apps/desktop/src/release/buildVersionTriple.test.ts`, the `FIXTURE_FILES` of
`apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts` (re-grep `0\.45` under `apps/desktop/src`).
Point `docs/stc/current-release.json` at this package's `release-notes.md`; interim notes with the sentinel
`STC-46 INTERIM NOTES`.
**Acceptance:** `node -p "require('./apps/desktop/package.json').version"` → `0.46.0`;
`python3 tools/release/resolve_release_notes.py --repo-root .` → this package's `release-notes.md`;
`cd apps/desktop && npm test -- buildVersionTriple buildLabelFixtureFreshness` passes. **RED:** the version prints
`0.45.0`.

## E0 — instruments

### E0.1 — The name guard
`scripts/name_term_guard.py`, `scripts/name_term_hashes.txt` (seeded by the lead in the dispatch prompt as hashes
only), a test with an invented word and its hash, a verify stage `name-terms` in the quick set, scoped to the new
folders of `technical-design.md §1` (missing folders are skipped until they exist). Also `--scan-stdin` (read a
diff from stdin) and `--token-shapes` (fail on text shaped like a GitHub token, `gh[pousr]_` or `github_pat_`), used
by G-K.
**Acceptance:** `python3 -m pytest scripts/tests/test_name_term_guard.py` passes; `bash scripts/verify.sh --only
name-terms` passes; a planted file with the invented word fails it. **RED:** the stage does not exist.

### E0.2 — Pack A shape census
`scripts/pack_shape_census.py` *new* reads a pack source folder and writes one row per (kind, field): count of
records, value types seen, whether the engine needs it. Run on `$CODEX_PACK_A_DIR/src`; the output (field names
and counts only, no record text) goes to `artifacts/epic_0/pack_a_shape.tsv`.
**Acceptance:** the row count equals the distinct (kind, field) pairs by a second implementation (`jq` or Python
one-liner in the receipt); totals: 42 kinds, 1,620 records. **RED:** the script does not exist.

### E0.3 — Baseline
One full verify at the base (`bash scripts/verify.sh`) and the print golden tests of the three systems; results to
`artifacts/epic_0/baseline.md`. This is the R-13 baseline.
**Acceptance:** every stage's result recorded with its `N passed` line; every `FAILED` attributed by name.

### E0.4 — The `packs-full` verify stage and the PR check (`gate`)
`scripts/verify.sh` runs only `-p codex-ingest` among the crates today (`run_ingest_full`). A new stage
`packs-full` in the full set runs `cargo test --locked -p <name>` for every crate under `crates/` except
`codex-ingest`, found from `crates/*/Cargo.toml`, and fails if it finds none. The PR check runs it too. So E3.1's
`formula-sheet` is tested with no second edit to `verify.sh`.
**Acceptance:** `bash scripts/verify.sh --only packs-full` quotes E2.1's `N passed` line for `codex-pack`; a copy
with `crates/codex-pack` removed fails the stage. **RED:** the stage does not exist.

### E0.5 — The closure listing and the name guard (discovered by E0.MC)
`python3 scripts/files_you_own.py <paths> | tee <artifact>` copies existing repo paths into a new file, and some of
those paths hold a guarded word. It happened in 5 of the 6 Run 0 cards that ran the listing (C1 pushed 6 such lines;
E0.1 and E0.4 redacted theirs before the commit; E0.3 and E0.MC did not store theirs; E2.1's listing had none), and `name_term_guard.py --scan-stdin` given plain text scans 0
lines and prints `0 hits` (E0.4's correction). The control (`AGENTS.md` rule 8): `scripts/files_you_own.py` writes
every output line that holds a guarded word (by `name_term_guard.line_hits`) as
`<existing path redacted: holds a guarded word; sha256 ...>` and prints the count of such lines on stderr;
`scripts/name_term_guard.py` gains `--plain` (with `--scan-stdin`: scan every line) and, without it, exits non-zero
when stdin has lines and none is a diff line. Tests named by what they check, with their inventory rows. No `gate`
file is touched. Lane `main`, Run A.
**Acceptance:** `python3 scripts/files_you_own.py kanban.md | sed 's/^/+/' | python3 scripts/name_term_guard.py
--scan-stdin` prints `0 hits` and exits 0; a plain file piped to `--scan-stdin` without `--plain` exits non-zero;
the new tests pass with their `Ran N tests` line. **RED:** the first command prints 154 hits in 1,408 lines and
exits 1 at `adff8a3519`.

### E0.6 — A push with a guarded word is refused (discovered by E1.MC)
A card's stored evidence copied existing repo text that holds guarded words, and the copy was pushed: C1's closure
listing (`66b71cbd2c`, E0.MC) and E1.7's RED output (`bcc55d4581`, E1.MC: a failed assertion printed the whole repo
README into `e1.7/red.txt`). E0.5 closed the listing; any other evidence file is still open, and the `name-terms`
stage scans only the new folders. Two pushed instances and five caught by hand is a missing mechanism (`AGENTS.md`
rule 8). The control: a tracked `pre-push` hook, installed once for every lane tree (the hooks folder is shared by
all worktrees), that pipes each pushed range's diff and commit messages to
`python3 scripts/name_term_guard.py --scan-stdin --token-shapes` and refuses the push on any hit, printing the file,
line and hash prefix only. `workflow-instruction.md §6` step 5 and the dispatch prefix name the install command and
the same scan on `CARD_BASE..HEAD` before the push (an unpushed commit is amended, never pushed). A test named by
what it checks, with its inventory row. No `gate` file is touched. Lane `main`, Run A.
**Acceptance:** in a scratch clone with the hook installed, a push of a commit whose added line holds a guarded
word exits non-zero and the remote ref does not move; a clean push passes; the test's `Ran N tests` line is quoted.
**RED:** `git config --get core.hooksPath` prints nothing and the shared hooks folder holds only samples
(`ls "$(git rev-parse --git-common-dir)/hooks" | grep -v sample` prints nothing).

### E0.7 — The return check refuses a gap with no card and a write outside the closure list (discovered by E4.MC)
Two retro keys have now fired three times or more in this package (`python3 scripts/retro.py summary`; the E4.MC
receipt holds the count command): `discovery-noted-without-a-card` (E1.MC, E2.MC, E4.MC: a receipt lists a gap
under `Does not cover`, says no card holds it, and adds none) and `fence-exit` (E1.MC, E2.MC, E4.1, E5.MC: a card writes a
file its `files_you_own.txt` does not list). `workflow-instruction.md §10` step 1 and `AGENTS.md` rule 8 make a
non-zero-exit check due at the third firing; the rule is only prose in the dispatch note today. The control: one
script the lead's return check runs on every returned card. It exits non-zero when (1) an item of the receipt's
`Does not cover` field names neither a card id of `kanban.md` nor the words "needs no card" with a reason, or
(2) a file in the card's commits (`git diff --name-only <base>..<sha>`) is neither in the card's
`files_you_own.txt`, nor the card's own receipt and evidence folder, `kanban.md`, `progress.md` and its retro
events file, nor named as a fence exit in the receipt. The script takes the receipt path and the two SHAs as
arguments (it names no package). A test named by what it checks, with its inventory row. Lane `main`, Run C.
**Acceptance:** the test plants a receipt with a gap that names no card (exit non-zero), the same receipt with the
card named (exit 0), and a commit that touches an unlisted file (exit non-zero); its `Ran N tests` line is quoted;
`workflow-instruction.md §6` step 9 names the command.
**RED:** no script in `scripts/` reads a receipt's `Does not cover` field.

### E0.8 — A cargo command at the limit waits or is refused (discovered by E3.MC)
The 3-cargo limit is a line in every dispatch prompt ("`pgrep -x cargo` must print < 3"). In Run B it was broken 5
times: E3.1, E3.3, E3.4, E3.5 and E4.1 each started a cargo command while 3 or more ran, and four of them had
printed the count in the same command without acting on it. The 5 incidents carry 4 different recurrence keys
(`cargo-limit-check-not-gating`, `cargo-limit-checked-not-gated`, `cargo-limit-ungated` twice,
`cargo-slot-not-gated`), so `scripts/retro.py summary` never showed one key at 5 (the count command is in
`artifacts/epic_3/E3.MC_cycle_receipt.md`, "Retro summary"). A warning is not a control (`AGENTS.md` rule 8;
`workflow-instruction.md §10` step 1: more than twice). The door already waits (`scripts/run_tests.sh`, its loop
on `MAX_CARGO`); the open path is a `cargo` started in a lane shell outside the door. The control: such a `cargo`
waits for a slot, with a limit, or exits non-zero at the limit (for example a `cargo` function that
`scripts/compile-cache.sh` defines, since every lane sources it before any cargo command, and that the door and
`scripts/verify.sh` pass through). `workflow-instruction.md §2.1` then names the control in place of the warning,
and one recurrence key, `cargo-limit`. A test named by what it checks, with its inventory row. **Write scope:**
`scripts/compile-cache.sh`; `scripts/run_tests.sh`; the test under `scripts/tests/`;
`docs/testing/test-inventory.*`; `workflow-instruction.md §2.1`. No `gate` file is touched. Lane `main`, Run C.
**Acceptance:** with 3 processes named `cargo` running, a `cargo` call in a shell that sourced
`scripts/compile-cache.sh` does not start its work (it exits non-zero, or waits to its limit and then does); with 2
running it starts; a run through the door is not held twice (changed by E7.1, 2026-12-09: every cargo start is counted, also inside a door run); the test's `Ran N tests` line is quoted. **RED:** that
test fails: with 3 running, the call starts.

### E0.9 — The door resets a guest that is out of disk (discovered by E3.MC)
When the door (`scripts/run_tests.sh`) cannot send the tree to a guest it runs the command on this box and writes
`sync failed` for that guest in the result file. In Run B the cause was a full guest disk 3 times (incident keys
`guest-disk-full` once, E5.4; `disk-full` twice, E5.MC on test-01 and E3.MC on test-02). Nothing cleared test-02
between E5.4's report and E3.MC's reset: 24 door runs of every package on this box, from 14:15:50Z to 19:49:16Z on
2026-12-07, carry `sync failed` for it and ran here instead, 29,998 s of local run time under the 3-cargo limit
(command: Python over `~/.local/state/codex-run-tests/results/*.json`, rows from `2026-12-07T13:23:41Z` whose
`guests` value for a guest holds `sync`; count, first and last `start`, sum of `seconds`). Each agent logged it or
did not see it; the reset that clears it (`--clean`) was run by hand twice. More than twice is a missing mechanism
(`AGENTS.md` rule 8, whose own example is `disk-full`). The control: when a send fails, the door reads the guest's
free space; under a limit, and with no cargo process on the guest, it resets the guest once by its own `--clean`
path and sends again; when it still cannot, it runs here as today and the result file's reason says the guest is
out of disk. `--usage` counts those runs. **Write scope:** `scripts/run_tests.sh`; `scripts/tests/test_run_tests.py`;
`docs/testing/test-inventory.*` (the row's purpose text). No `gate` file is touched. Lane `main`, Run C.
**Acceptance:** `python3 -m unittest scripts/tests/test_run_tests.py` passes with cases, against a stand-in guest:
a failed send with the disk under the limit resets once and the command then runs on the guest; a failed send with
the disk free does not reset; a guest with a cargo process is not reset; the `Ran N tests` line is quoted.
**RED:** the first case fails: the door runs the command here and resets nothing.

### E0.10 — The return check passes a card that wrote only the files its card names (discovered by E2.11)
`scripts/files_you_own.py` lists the files that depend on a symbol or a path, and not the path itself. So a card that
writes exactly the files its card text names fails E0.7's check: `python3 scripts/receipt_return_check.py
docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.10_cycle_receipt.md 071495d4b4^ 071495d4b4` prints 3 `REFUSED` lines
(`crates/codex-pack/src/lib.rs`, `docs/packs/formulas.md`, `docs/packs/safety.md`), all three inside E2.10's write
scope. E2.11 and E3.7 passed only because each agent added its own file to the list by hand. A control that refuses
correct work gets worked round. The fix, one of: the closure listing prints each path it was given (a file that
exists) at the top of its output; or the return check also accepts a path the listing's arguments named. The check
must still refuse a file the card did not name. **Write scope:** `scripts/files_you_own.py`;
`scripts/receipt_return_check.py`; their tests under `scripts/tests/`; `docs/testing/test-inventory.*` (purpose
text). No `gate` file. Lane `main`, Run C.
**Acceptance:** a test: a planted card whose commit touches only a path it named passes (exit 0) with no hand edit of
its list; the same card with one more, unnamed file is refused (exit non-zero); the `Ran N tests` line is quoted;
E0.7's three planted cases still hold. The receipt says what the check prints for E2.10's own commit and why.
**RED:** the first case fails: the named path is refused.

### E0.P — Run plan
`artifacts/epic_0/run-plan.md`: per run, cards, lanes, a time projection from E0.3's timings.
**Acceptance:** every card in exactly one run; projection per run with its command.

### E0.MC — Merge check (fable)
Re-verify Run 0 (C1, E0.1, E0.3, E0.4, E2.1) on `origin/tranche-46`; retro summary. Then, by Q-7:
**yes** — the lead opens the PR `tranche-46` → `develop` for Run 0, merges it when the checks are green, watches
the `develop` publish to green, and writes `STC-47 MAY CUT FROM develop AT <sha>` in `progress.md`; **no** — it
writes `STC-47 MAY START; SHARED LINES RESOLVE AT THE SECOND MERGE` (the higher version wins).
**Then the lead, not the MC agent** (operator, 2026-12-06: STC-46 makes the STC-47 worktree and tells the
operator; the operator refines and starts STC-47 in a new session): run
`git fetch origin && git worktree add -b stc-47-intake .worktrees/stc-47-intake origin/develop` from the main
checkout's root (stop if the path or branch exists, and report); write `STC-47 WORKTREE: .worktrees/stc-47-intake
AT <sha>` in `progress.md`; send the operator a push notification: *"STC-46 Run 0 is done. STC-47 can start. Worktree:
/home/ubuntu/workspace/repos/codex/.worktrees/stc-47-intake"*. The STC-46 run does not write in that tree and does
not wait; Run A goes on.
**Acceptance:** the Run 0 gates pass on `origin/tranche-46`; the `progress.md` line exists; with Q-7 yes,
`git merge-base --is-ancestor <Run 0 tip> origin/develop` exits 0; `git worktree list` shows `.worktrees/stc-47-intake`;
the notification is sent.

## E1 — the pack rules (`docs/packs/`)

### E1.1 — Manifest and record schemas
`docs/packs/schema/manifest.schema.json`, `record.schema.json`, `kinds/*.schema.json` for the kinds the engine
reads (`technical-design.md §3`), from E0.2's census. Rules version `1.0`. Limits of D-16 in the schema.
**Acceptance:** a schema test validates the example pieces in `docs/packs/schema/examples/` (valid pass, each
invalid one fails for its stated reason). **RED:** the folder does not exist.

### E1.2 — Formula grammar
`docs/packs/formulas.md` and the formula string's schema pattern. Every shape of the needs table in `intake.md` is
listed with an invented example.
**Acceptance:** every one of Pack A's 13 `derived_value` formulas is accepted by the grammar's test (run against
`$CODEX_PACK_A_DIR`, counts only in the receipt). **RED:** no grammar file.

### E1.3 — Build steps
`docs/packs/build-steps.md` and `kinds/creation_step.schema.json`: the screen pieces (pick list, point-buy row,
array assignment, typed rolled value, kit-or-money, text box) and how a step names one.
**Acceptance:** all 7 of Pack A's `creation_step` records map to pieces in the test; a step with an unknown piece
fails. **RED:** no schema.

### E1.4 — Sheet layout
`docs/packs/sheet-layout.md`, `layout.schema.json`: pages, the 12-column grid, the pieces of
`technical-design.md §6`, the foot line.
**Acceptance:** the example layout passes; one naming an unknown piece fails. **RED:** no schema.

### E1.5 — The example pack
`docs/packs/example/`: an invented game (invented names, numbers and text) with at least: 3 abilities, 2 derived
values (one with `ceil`), 1 track, 2 creation steps (a pick list and a point-buy row), 1 slot container, a sheet
layout, maker and licence.
**Acceptance:** every file passes its schema; the name guard passes on it.

### E1.6 — The docs and the AI page
`docs/packs/README.md`, `versions.md`, `safety.md`, `ai-start-here.md`: the three kinds of pack maker; the loop
build → check → fix; what never goes in a pack.
**Acceptance:** every rule in `safety.md` and `versions.md` names the checker check that holds it (R-18); a link
check over `docs/packs/` finds no broken link.

### E1.7 — The README section (`readme`)
A **Rule packs** section in `README.md` pointing at `docs/packs/README.md` and `docs/packs/ai-start-here.md`.
**Acceptance:** the section exists; its links resolve.

### E1.MC — Merge check (fable)
R-18 read both ways for E1's part; name guard; retro summary.

## E2 — the checker (`crates/codex-pack`)

### E2.1 — Read the file, safety first
Read a `.codexpack` (gzip tar); refuse by R-1 and D-16; check the SHA list. Adds the `flate2` and `tar` crates.
**Acceptance:** `cargo test -p codex-pack read_` passes: a good file reads; a file with `..`, a link, a script
member, an oversize image, a PNG whose bytes are not PNG, and a bad SHA are each refused with its own error.
**RED:** the crate does not exist.

### E2.2 — Manifest and the version rule
Manifest schema; `rules_version` rule of `decisions.md §4.3`; `maker` and `license` required.
**Acceptance:** `cargo test -p codex-pack manifest_` passes, including newer-minor, older-major, missing-maker,
missing-licence cases with their messages.

### E2.3 — Records against the schema
`jsonschema` crate; schemas embedded from `docs/packs/schema/` at build time; counts; the record limit.
**Acceptance:** `cargo test -p codex-pack records_` passes; a schema change in `docs/packs` changes the check
without a code change (a test edits a copy of a schema).

### E2.4 — Links between records
Pointers, `choices.from`, formula names, layout pieces, no URL followed, no file path.
**Acceptance:** `cargo test -p codex-pack links_` passes, one case per rule.

### E2.5 — Errors that say how to fix
The report shape of `technical-design.md §4`; all errors, not the first.
**Acceptance:** a pack with 5 planted errors reports exactly 5 lines, each with member, record, field and a `Fix:`.

### E2.6 — The binary
`codex-pack-check <file-or-src-dir>`; builds a pack from a source folder the way the Pack A build does; install
line in `docs/packs/README.md`.
Holds no token: E0.4 made the `packs-full` stage in Run 0.
**Acceptance:** `cargo run -p codex-pack --bin codex-pack-check -- docs/packs/example` exits 0; the planted-error
copy exits non-zero; `cargo install --path crates/codex-pack` works in a clean `CARGO_HOME`;
`bash scripts/verify.sh --only packs-full` runs and quotes its `N passed` line.

### E2.7 — The checker holds every doc rule (discovered by E1.MC)
E1.MC planted one error per rule the pages state outside the two rules tables and ran the built checker on each:
of 39 cases, 15 that a page says are refused pass with `0 errors`
(`artifacts/epic_1/e1.mc/doc_rule_probe.tsv`, rows with `agree` = `NO`; made by `doc_rule_probe.py` beside it).
R-18 and R-3 need each refused by the checker, since a pack maker is told the pack is done when the checker passes it:
- **`formulas.md`, 11:** the grammar itself (the eight shapes of its Rejected table that use only legal characters:
  an operator with nothing after it, an unclosed bracket, two values with no operator, `ceil` with two arguments,
  `max` with one, a die in a product, a die inside a function, more than one comparison); a comparison outside an
  effect's `when`; a value named by a function name; a value named by a word of the shape of a die.
- **`build-steps.md`, 3:** two steps with one `order`; two pieces of one step with one `name`; a `from_choice`
  naming a pick list of a later step.
- **`sheet-layout.md`, 1:** a `track` piece whose pointer names a record of another kind.
The checker gains the checks (a recogniser of the grammar in `crates/codex-pack`; E3.1's engine parser must give the
same yes or no on every row of the two example tables of `formulas.md`), each with its own error, its `Fix:` line
and a `## The rules` row in `docs/packs/safety.md` (`scripts/tests/test_pack_rule_docs.py` fails until each new
error has one). `formulas.md` "checked by the pack checker (E2)" then holds as written. **Write scope:**
`crates/codex-pack/**`; `docs/packs/safety.md`; `docs/packs/schema/**` only if a rule is held by a schema instead;
`docs/testing/test-inventory.*`. Lane `rules` has no card that writes `docs/packs/` left. Lane `checker`, Run A.
**Acceptance:** `cargo test --locked -p codex-pack` passes with a test that plants each of the 15 cases in the
example pack and gets exactly one error line naming its field, and passes every row of the Accepted table of
`formulas.md`; `python3 -I docs/stc/stc-46-rule-packs/artifacts/epic_1/e1.mc/doc_rule_probe.py docs/packs/example
<the built codex-pack-check> <a scratch folder>` prints 0 rows with `agree` = `NO` of 39, and the table is in the
receipt; `test_pack_rule_docs` passes; `bash scripts/verify.sh --only packs-full` quotes its `N passed` line.
**RED:** the probe prints 15 `NO` rows of 39 at `bcc55d4581`.

### E2.8 — The checker refuses a die in an effect's `when` (discovered by E3.1)
The engine never rolls (D-15), so it cannot decide a condition that holds a die: E3.1's `parse_condition` refuses
`d20 >= GRT`. The checker's `parse_formula` passes it (a die is a legal top-level term on either side of the
comparison), and `formulas.md` does not say a `when` holds no die. So a pack the checker passes can hold a `when`
the engine refuses. The checker gains the refusal (one `LinkError::Formula` at the `when`, its `Fix:` line and its
`safety.md` row), and `formulas.md` "Where a formula may stand" says a condition holds no die. **Write scope:**
`crates/codex-pack/**`; `docs/packs/formulas.md`; `docs/packs/safety.md`; `docs/testing/test-inventory.*`. Lane
`checker`, Run B.
**Acceptance:** `cargo test --locked -p codex-pack` passes with a test that plants `d20 >= GRT` as an effect's `when`
in the example pack and gets exactly one error line naming that field; `test_pack_rule_docs` passes. **RED:**
`cargo test --locked -p codex-pack` with that test added fails (0 errors for the planted pack).

### E2.9 — The checker reads prose that opens with a scheme word as prose (discovered by E4.1)
`is_url` (`crates/codex-pack/src/lib.rs`) refuses any whole string that *starts* with `data:`, `file:`, `http:` and
the like, so a printed sentence that opens with such a word and a colon (prose with spaces) is refused as a web
address. Pack A has one such text field after E4.1, a printed line the pack may not change. The check keeps
refusing a real address (no space in it) and lets a string with a space after the scheme word through; its
`safety.md` row says so. **Write scope:** `crates/codex-pack/**`; `docs/packs/safety.md`;
`docs/testing/test-inventory.*`. Lane `checker`, Run B.
**Acceptance:** `cargo test --locked -p codex-pack` passes with a test that plants, in the example pack, a text
field `Data: a printed sentence.` (0 errors) and a field `data:text/plain,x` (exactly one web-address error);
`codex-pack-check src` in the Pack A checkout prints 0 web-address lines (local). **RED:** that test fails (1 error
for the sentence); the Pack A run prints 1 web-address line (E4.1's receipt).

### E2.10 — The checker refuses a die where the engine computes a number (discovered by E3.MC)
The engine never rolls (D-15). It prints a die only for a derived value's `formula` (and each `by_choice`
formula): there the row's value is print text. Every other formula field must give a number, so the engine refuses
a die in an effect's `value`, `cap` or `minimum` (`Effect::new`), in a track's `max` (`Track::new`) and in a
container's `slots` (`SlotContainer::new`): the effect is dropped with an error line; the track or the container
gives an error line and no row. The checker's `parse_formula` passes a top-level die in all five fields, and
`formulas.md` "Dice" says a top-level die is legal in a formula, with no word on the field. So a pack the checker
passes can lose a row in the app. Shown by running both programs on 9 planted copies of the example pack:
5 `NO` of 9 (`artifacts/epic_3/e3.mc/die_probe.tsv`; the `when` case agrees since E2.8; the derived-value case
agrees). E3.2's receipt named the effect half under "Does not cover" with no card. Pack A holds none today (local
count: 0 of 117 effect values, 0 of 1 container, no track). The checker gains the refusal (one `LinkError::Formula`
at the field, its `Fix:` line, its `safety.md` row), and `formulas.md` ("Where a formula may stand", "Dice") says a
die stands only in a derived value's `formula` or `by_choice` formula. This follows E2.8: the page and the checker
move to the engine, because a number field cannot print a die. **Write scope:** `crates/codex-pack/**`;
`docs/packs/formulas.md`; `docs/packs/safety.md`; `docs/testing/test-inventory.*`. Lane `checker`, Run C.
**Acceptance:** `cargo test --locked -p codex-pack` passes with a test that plants `d6 + 1` in each of the five
fields of the example pack and gets exactly one error line naming that field each time, and 0 errors for
`d20 + NRV` as a derived value's `formula`; `test_pack_rule_docs` passes; the probe
(`artifacts/epic_3/e3.mc/die_probe.py`, with `engine_runner.rs` built as its header says) prints 0 `NO` of 9.
**RED:** that test fails (0 errors for each of the five planted packs); the probe prints 5 `NO` of 9.

### E2.11 — The checker's die refusal is tested in the shapes E2.10 did not plant (discovered by the lead's return check)
E2.10's receipt lists four shapes under "Does not cover" with no card, and `scripts/receipt_return_check.py` (E0.7)
refuses that. The shapes: a die in a `by_choice` formula of a derived value (legal; the example pack has 0
`by_choice` records, so no test plants one); a die that is the whole value (`d6`) in each of the five number fields
(refused); an effect on a record kind other than the one the unit test uses (refused the same way); `d20 + NRV` in
an effect's `value` and in a track's `max` (refused). Tests only: if a test shows the checker is wrong, fix it test
first in `crates/codex-pack/**`. **Write scope:** `crates/codex-pack/**`; `docs/testing/test-inventory.*`. Lane
`checker`, Run C.
**Acceptance:** `cargo test --locked -p codex-pack` passes with one case for each shape above (the `N passed` line is
quoted); `python3 scripts/receipt_return_check.py` on the E2.10 receipt and on this card's receipt prints `OK`.
**RED:** no test plants a die in a `by_choice` formula (`awk '/by_choice/' crates/codex-pack/tests/*.rs crates/codex-pack/src/*.rs | awk '/d6|d20/' | awk 'END{print NR}'` prints 0, or the new test is absent).

### E2.MC — Merge check (fable)
R-18 both ways (every rule has a check; every check is in the docs); clippy; retro summary; closes Run A.

## E3 — the `formula-sheet` engine (`crates/formula-sheet`)

### E3.1 — Formulas
Parse and compute the grammar of E1.2.
**Acceptance:** `cargo test -p formula-sheet formula_` passes; every example in `formulas.md` computes to its
stated value; a die expression returns print text.

### E3.2 — Effects
`add`, `set`, `when`, `cap`, `minimum`; stacking `sum` and `highest`.
**Acceptance:** `cargo test -p formula-sheet effect_` passes, one case per field.

### E3.3 — Tracks
Two-value tracks; reading either side.
**Acceptance:** `cargo test -p formula-sheet track_` passes.

### E3.4 — Gear and slots
Worn-gear field reads; slot containers.
**Acceptance:** `cargo test -p formula-sheet gear_` passes; an over-full container is a warning row, not a crash.

### E3.5 — Explanation rows for a whole pack
Compute every ability, derived value and track of a character into rows `{id, label, value, parts}`.
**Acceptance:** the example pack's sample character gives the rows in `docs/packs/example_expected_rows.json`
(beside the pack folder: every file in it is a pack member; E3.5's correction);
Pack A's 13 formulas compute for a sample build (local, `$CODEX_PACK_A_DIR`; counts in the receipt).

### E3.6 — A row's parts account for its value under a cap, a minimum or two sets (discovered by E3.MC)
An explanation row is `{id, label, value, parts}`, and the sheet tab and the print show its parts and derive no
number (R-7). `apply_effects` bounds a value by the lowest `cap` and the highest `minimum` of the effects on it,
and takes the largest of several `set`s; `Ctx::effect_parts` (`crates/formula-sheet/src/rows.rs`) lists every add
and every set and never a bound. So the parts do not give the value in 3 of 3 planted cases on the example pack
(`artifacts/epic_3/e3.mc/cap_probe.tsv`): base 10 and `+5` under a cap of 12 show `10`, `+5` and the value 12;
`-8` under a minimum of 6 shows `10`, `-8` and the value 6; two sets show `= 3` and `= 7` and the value 7. E3.5's
receipt named the cap and minimum half and gave it to E6.3 or E6.4, which may not derive a part the engine does
not give (R-7). No example or Pack A record has an effect `cap` or `minimum` today (0 of 117 Pack A effects; local
count), and E4.4 may write 12 of them. The row gains one part for the bound that changed the value (`cap` or
`minimum`, with the bound's value, as a derived value's own `minimum` already does), and shows only the set that
counts. A track's max row (`<track>.max` effects) gets the same parts. **Write scope:** `crates/formula-sheet/**`;
`docs/testing/test-inventory.*` (purpose text). Lane `engine`, Run C, before E6.3 reads the parts.
**Acceptance:** `cargo test --locked -p formula-sheet rows_` passes with one case each for a cap that binds, a
minimum that binds, a cap that does not bind (no part) and two sets; the example pack's expected rows are unchanged;
`python3 -I artifacts/epic_3/e3.mc/cap_probe.py …` prints 0 `NO` of 3; `bash scripts/verify.sh --only packs-full`
passes. **RED:** those cases fail; the probe prints 3 `NO` of 3.

### E3.7 — A row's bound parts are tested in the shapes E3.6 did not plant (discovered by the lead's return check)
E3.6's receipt lists five shapes under "Does not cover" with no card, and `scripts/receipt_return_check.py` (E0.7)
refuses that. The shapes: a cap and a minimum on one row that both bind (a minimum above the cap); a `when` that
turns a bound off; `highest` stacking with a bound; two sets of equal value; a cap or a minimum written as a
formula. In each, the row's parts must account for its value, as `apply_effects` computes it. Tests only: if a test
shows the parts do not account for the value, fix `rows.rs` test first. The example pack's expected rows do not
change. **Write scope:** `crates/formula-sheet/**`; `docs/testing/test-inventory.*`. Lane `engine`, Run C.
**Acceptance:** `cargo test --locked -p formula-sheet rows_` passes with one case for each shape above (the
`N passed` line is quoted); `python3 scripts/receipt_return_check.py` on the E3.6 receipt and on this card's receipt
prints `OK`. **RED:** those five cases are absent.

### E3.MC — Merge check (fable)
`bash scripts/verify.sh --only packs-full` runs both crates' tests (the `N passed` line names `formula-sheet`).

## E4 — Pack A meets the rules (in `$CODEX_PACK_A_DIR`; D-4)

### E4.1 — Fields to rules 1.0
A committed map file renames fields; `maker`, `license`, `rules_version`, `engine` in the manifest.
**Acceptance:** `codex-pack-check $CODEX_PACK_A_DIR/src` reports 0 errors except layout; Pack A's own tests pass.
**RED:** the checker reports the rename errors (count in the dispatch log).

### E4.2 — The sheet layout
`layout/sheet.json` from the 119 `sheet_field` records.
**Acceptance:** the checker reports 0 errors; every `sheet_field` record is placed or listed in the receipt by
reason (the populations sum to 119).

### E4.3 — Shared checker and release
Pack A's `scripts/pack_check.py` calls `codex-pack-check`; release `v0.2.0` with one `.codexpack` asset.
**Acceptance:** `gh release view v0.2.0 -R "$PACK_A_REPO" --json assets` lists one `.codexpack`; the checker passes
on the downloaded file.

### E4.MC — Merge check (fable)
R-17: the Pack A diff holds only D-4's kinds of change (`git -C "$CODEX_PACK_A_DIR" diff --stat v0.1.0 v0.2.0`).

### E4.4 — The text-kept effects that target a value the engine computes (discovered by E4.MC)
E4.1 kept every draft effect rules 1.0 cannot hold as written under `effects_draft0` (352 of 469 entries stay text
only). 25 of those 352, in 22 records (`constellation_node` 14, `mutation` 5, `feature` 4, `action` 2), name a
target the engine does compute (an ability or a derived value) and are text only because they carry one more key:
`cap_exception` 12, `when` 11 (one with `value_text`), `regenerates_out_of_combat` 2. A character that holds one of
those records gets an engine row that leaves the effect out, and E6.5's check (no printed number outside the
explanation rows) cannot see it. The count command is in the E4.MC receipt. For each of the 25: write it as a
rules 1.0 effect (a `when` the grammar reads; an add with its `cap`), or keep it text and show that no build
through Pack A's 7 creation steps can hold its record (D-14: creation only). No book re-reading and no new record:
every value is already in `effects_draft0`. **Write scope:** the Pack A repo, lane `packa`. **Precondition, an
operator yes:** D-4 names release `v0.2.0`; a record change here needs a second release, which D-4 does not name.
With no record changed (all 25 shown out of reach at creation) no release and no yes is needed.
**Acceptance:** the receipt lists the 25 by kind and extra key with one of the two outcomes each (the populations
sum to 25); `codex-pack-check` reports 0 errors and Pack A's own tests pass; if a record changed, the new release
holds one `.codexpack` asset and `kanban.md` names the tag E6.5 pulls.
**RED:** the E4.MC count prints 25, not 0.

## E5 — the app gets packs

### E5.1 — The store
`apps/desktop/src-tauri/src/packs/store.rs` *new*: store, list, load and check at start (D-12).
**Acceptance:** desktop `cargo test packs::store` passes: a stored good pack lists; a stored bad pack lists with
its errors and is not offered.

### E5.2 — Upload one file
**Acceptance:** a Tauri command test stores the example pack built at test time; a bad file stores nothing and
returns every error.

### E5.3 — The GitHub source
Latest release, exactly one asset, check at each start, keep the last pack on failure (D-11). `ureq`.
**Acceptance:** tests against a local HTTP stand-in for the API (test-only) cover: new version, same version, no
asset, two assets, 401, network down; then one real pull of `$PACK_A_REPO` (local lane, never a guest).

### E5.4 — The key
`keyring`; R-5.
**Acceptance:** a test stores, reads and deletes a key; a test runs a failed pull and asserts the key's text is in
no log line and no error text.

### E5.5 — The pack screen
`apps/desktop/src/packs/` *new*: list, add from GitHub (with key), add from a file, remove, show errors.
**Acceptance:** `cd apps/desktop && npm run typecheck && npm test -- packs`; a UI smoke row adds the example pack and
reads its maker and licence on screen.

### E5.6 — The landing screen (`landing`)
Packs listed beside today's systems; Pack A's hard-coded coming-soon tile removed.
**Acceptance:** the landing test shows a loaded pack by its manifest name; the name guard passes on the changed
file's added lines.

### E5.MC — Merge check (fable)

### E5.7 — The pack key and the pull are tested on macOS and Windows (`gate`) (discovered by E5.MC)
The app ships for Linux, Windows and macOS (`.github/workflows/publish-tester-release.yml`), and `keyring` is built
with a different back end on each (`apps/desktop/src-tauri/Cargo.toml`: `apple-native`, `windows-native`,
`sync-secret-service`). E5.3, E5.4 and E5.5 ran on Linux only: 0 of 2 other systems ran one pack test. A Linux host
with no key service at all was not run either (E5.4's receipt, items 3 and 8). **Write scope:**
`.github/workflows/**` (one job, or one step in the macOS and Windows jobs that exist);
`apps/desktop/src-tauri/src/packs/key.rs` (only if a back end needs it, and one test for a host with no key
service); `docs/testing/test-inventory.*`. Lane `import`, Run C.
**Acceptance:** a workflow run on `macos-latest` and on `windows-latest` shows
`cargo test --locked packs::` with 0 failed and the same `N passed` as Linux (the receipt quotes the three lines
and the run id); on Linux, a test with no session bus and no runtime folder gets an error text from `save_pack_key`
within 5 s (no hang, no key text in it). **RED:** `grep -c "packs::" .github/workflows/*.yml` prints 0 for every
file.

### E5.8 — A pack is added from GitHub with a key, and removed, on the real screen (discovered by E5.MC)
E5.5's smoke row adds a pack from a file. No row and no run drives "Add from GitHub" on the real screen: it needs
the network and, for a private repo, a key that never goes into a file or onto a guest. So 3 of the 6 pack commands
(`save_pack_key`, `add_github_pack`, `forget_pack_key`) have 0 calls through the app's own command layer; their
argument names agree with `packStore.ts` by reading only (`list_packs`, `upload_pack` and `remove_pack` are driven
by the three pack smoke rows). E5.3's one real
pull stored nothing, because Pack A's release then failed the checker. **Write scope:** this card's receipt and
evidence (counts only); a fix in `apps/desktop/src/packs/**` or `apps/desktop/src-tauri/src/packs/**` only if the
run shows a defect, test first. Lane `import`, local only (the key), Run C; after E4.MC (Pack A `v0.2.0`).
**Acceptance:** with the `run-desktop` skill on this box, the key read from the environment and typed by the
driver (never written, never on a command line that is logged): Settings, Packs, the repo and the key, Add from
GitHub; the screen says `Added` with the pack's manifest name and version, the row says it is from GitHub and
`Ready`; the landing screen lists it; Remove takes it off both; a second add with no key typed fails with
`the key does not open this repo` (the key was forgotten). The receipt quotes the screen lines with the pack's name
left out, and `real_pull_of_a_private_pack_repo` passes with 1 pack stored. **RED:** today the add ends with the
checker's errors on screen and nothing stored (Pack A's release is not rules 1.0).

### E5.9 — The rule-set id type is read from the tiles (`landing`) (discovered by E5.MC)
E5.6 removed the hard-coded pack tile, but the tile's id is still a member of the `RuleSetId` union in
`apps/desktop/src/characterHub/LandingScreen.tsx`: the union is one line that also holds the other systems' ids, so
any edit of it adds a line the push guard refuses. The member is dead (no tile has it). The way that adds no
guarded word: delete the line and derive the type from `RULE_SETS` (whose lines do not change), so the type cannot
name an id that has no tile. **Write scope:** `LandingScreen.tsx`, and a file that stops compiling because it names
the dead id. Lane `import`, Run C.
**Acceptance:** `cd apps/desktop && npm run typecheck && npm test` pass; the line that declares `RuleSetId` holds
no quoted text (`awk '/type RuleSetId/ && /\x27/' apps/desktop/src/characterHub/LandingScreen.tsx` prints
nothing); the push scan passes on the commit. **RED:** that awk prints 1 line.

### E5.10 — The smoke runner's launch does not fail while the app is alive (discovered by E5.MC)
The incident key `ui-smoke-cold-build-launch-timeout` fired 3 times in Run B (E5.5 once, E5.MC twice;
`python3 scripts/retro.py summary --since 2026-12-07T13:23:41Z --json`, `incidents.by_recurrence_key`): `driver.sh
launch` ends with `App process exited before a window titled 'Codex' appeared`, while its own next lines say the
app process is alive and list its window under the start title. It happened on the first launch after a Rust
source change (the dev binary is built again) and on a launch while the box held 3 cargo processes. Each firing
loses one smoke run and leaves the app running. More than twice is a missing mechanism (`AGENTS.md` rule 8).
**Write scope:** `apps/desktop/.claude/skills/run-desktop/driver.sh`; `apps/desktop/scripts/ui-smoke/run.mjs` and
`lib/**`; `docs/testing/test-inventory.*`. Lane `import`, Run C, before the next screen card.
**Acceptance:** a test drives the launch wait against a stand-in process that shows its window title late: it
fails before the change with that line and passes after; `node scripts/ui-smoke/run.mjs --only landing-render`
passes 3 times in a row, each started right after `touch apps/desktop/src-tauri/src/main.rs`; a launch that does
fail leaves no app process (`pgrep` count 0, quoted). **RED:** the stand-in test fails with the line above.

### E5.11 — The desktop test targets build on Windows (discovered by E5.7)
`apps/desktop/src-tauri/tests/packaged_resources.rs` line 14 imports `std::os::unix::fs::symlink` with no `cfg`, so
`cargo test --locked` in `apps/desktop/src-tauri` stops on `windows-latest` with `error[E0433]: cannot find unix in os`
before any test runs (run 47941313095, job 147055248786). E5.7's workflow runs `--bin codex-desktop packs::` to step
round it; no Windows run reaches the desktop crate's integration tests. **Write scope:**
`apps/desktop/src-tauri/tests/packaged_resources.rs`; `.github/workflows/pack-key-tests.yml` (drop `--bin
codex-desktop`); `docs/testing/test-inventory.*`. Lane `import`, Run C.
**Acceptance:** a `windows-latest` run of `.github/workflows/pack-key-tests.yml` with `cargo test --locked packs::`
shows 0 failed and the same `N passed` as Linux; Linux's `packaged_resources` test still passes. **RED:** the
Windows job of run 47941313095 fails with the `E0433` line above.

## E6 — a character from a pack

### E6.1 — The adapter and the save (`save`)
`apps/desktop/src-tauri/src/packs/character.rs` *new*; the commands of `technical-design.md §7.7`; the save
envelope's `pack` object (D-13); warning rows for missing records.
**Acceptance:** tests: save and load a pack character; load it after the pack drops a record it uses → a warning
row; an old save of each existing system still loads (R-9).

### E6.2 — The build screens
Generic pieces in `apps/desktop/src/packs/build/` *new*; the steps in `order`.
**Acceptance:** a UI smoke row makes an example-pack character through every step; the vitest suite covers each
piece.

### E6.3 — The sheet tab
Renders explanation rows by the layout; no number derived in TypeScript (R-7).
**Acceptance:** the sheet test shows every row of `docs/packs/example_expected_rows.json`; the R-7 audit on added lines is clean.

### E6.4 — The print
`pack_print` → `SheetDocument` → the Typst frame; the foot line.
**Acceptance:** a print golden test for the example character; the PDF's text holds the maker and licence line.

### E6.5 — End to end with Pack A (`gate`)
A test that pulls Pack A `v0.2.0` with `PACK_A_REPO`/`PACK_A_TOKEN`, makes a character through every Pack A step
by a scripted choice list, and prints it; a CI job runs it with the secrets.
**Acceptance:** the test passes locally and in the PR check; with the secrets unset it fails (R-12); the printed
text holds no number that is not an explanation row (a test compares).

### E6.6 — The sheet tab on the pack character's screen (discovered by E6.3)
E6.3's `PackSheetTab` (`apps/desktop/src/packs/PackSheetTab.tsx`) takes the rows, the picks, the pack's layout and
the pack's records (kind, name, text). `PackView` (`apps/desktop/src-tauri/src/packs/character.rs`) carries the rows
and the character but not the layout or the records, and no screen hosts the tab: the pack tiles on the landing
screen open nothing (E6.2 builds the screens). This card gives the tab its inputs from Rust (the layout read from the
stored pack, as `pack_print` reads it, and the records the `list` and `rule_text` pieces name) and puts the tab on
the pack character's screen.
**Acceptance:** a desktop test: `pack_load_character` (or one command beside it) returns the example pack's layout
and records; a UI smoke row opens the example character's sheet tab and the screen shows the Stamina row's value and
its part (quoted); the R-7 audit on added lines is clean.

### E6.7 — The pack character's screen prints the sheet (discovered by E6.MC)
Done item 4 is "make and print a Pack A character from the loaded pack". `pack_print` is a registered command
(`apps/desktop/src-tauri/src/main.rs`) that writes the PDF and opens it, and E6.4's and E6.5's tests call the
function under it. No screen calls it: `grep -rs "'pack_print'" apps/desktop/src --include=*.ts --include=*.tsx`
prints nothing, and the saved screen of `PackBuildScreen` holds one control, `Close` (E6.MC's smoke screenshot).
E6.4's receipt named E6.2 for the command ("its screens call it"); E6.2 did not add it. So a person using the app
can make a pack character and read its sheet tab, and cannot print it. This card puts the print on the pack
character's saved screen: Print and Save PDF, with the paper choice, by the pieces today's print dialog already
uses where they fit (`apps/desktop/src/boundary/saveSheetPdf.ts` is the systems' boundary; a pack character goes
through `pack_print`, not through a system's print path). A refused print shows the command's error lines. No number
is derived in TypeScript (R-7). **Write scope:** `apps/desktop/src/packs/build/PackBuildScreen.tsx`,
`apps/desktop/src/packs/build/buildSteps.ts`, their tests, `apps/desktop/scripts/ui-smoke/spec.json` and the
rendered inventory, `docs/testing/test-inventory.*`; `apps/desktop/src-tauri/src/packs/character.rs` only if the
command's request needs a field. No Pathfinder, Starfinder or Pack B module (R-13). Lane `character`, Run C.
**Acceptance:** a UI smoke row makes the example character, saves a PDF from its screen to a path, and the file
exists, is a PDF and its text holds the pack's maker and licence line (quoted); a vitest covers the refused print;
the R-7 audit on added lines is clean. **RED:**
`grep -rqs "'pack_print'" apps/desktop/src --include=*.ts --include=*.tsx` exits 1.

### E6.8 — A saved pack character opens again (discovered by E6.MC)
R-9: "A pack character loads after its pack updates; a missing record is a warning row, never a crash."
`pack_load_character` is registered and tested (E6.1), and no screen calls it
(`grep -rs "'pack_load_character'" apps/desktop/src --include=*.ts --include=*.tsx` prints nothing); no command
lists `pack-characters/`. The sheet shows once, right after Finish and save; after `Close` the app has no way back
to the character, so the warning row of R-9 can never reach a person, and E6.7's print is lost with the screen.
E6.1, E6.2 and E6.6 each wrote this down as "needs no card"; the merge check does not agree: the requirement and
`technical-design.md §7.7` ("On load, every record the character names that the current pack lacks becomes a
warning row on that line") are launch scope, and a load no person can start is not a load. This card adds a command
that lists the saved pack characters of a stored pack (id, the label the print uses, the pack version it was saved
with), shows that list where the pack's tile opens the build screens, and opens one on the same saved screen (the
sheet tab, E6.7's print, the warning rows). `pack_compute` has 0 callers too: the card uses it or says in its
receipt why it stays registered. **Write scope:** `apps/desktop/src-tauri/src/packs/character.rs`,
`apps/desktop/src-tauri/src/main.rs` (one registration), `apps/desktop/src/packs/build/**`,
`apps/desktop/src/characterHub/CharacterHubPage.tsx` (the pack mode only; not `LandingScreen.tsx`, token `landing`),
their tests, the smoke spec and inventories. Lane `character`, Run C, after E6.7.
**Acceptance:** a desktop test lists two saved characters of the example pack and none of another pack; a UI smoke
row makes the example character, closes its screen, opens it again from the list and reads the Stamina row and its
part (quoted); a desktop or vitest case opens a character whose pack has dropped a picked record and the screen
holds the warning row; SAVED CHARACTERS LOAD: a file written before this card opens. **RED:**
`grep -rqs "'pack_load_character'" apps/desktop/src --include=*.ts --include=*.tsx` exits 1.

### E6.MC — Merge check (fable)
R-13: the full verify and the three systems' print golden tests against E0.3's baseline.

## E7 — closure

Procedure: `workflow-instruction.md §11` (the order is binding). One section per card, so the run script finds each.

### E7.1 — Final scan, retrospective, sweep (fable)
`workflow-instruction.md §11` steps 1 to 3.
**Acceptance:** every gate of `acceptance-and-verification.md §1` holds; `docs/retro/rule-packs-retrospective.md`
exists and `references/README.md` cites it; the sweep's found and removed counts are in the receipt.

### E7.2 — Release notes and pointer (sonnet)
`workflow-instruction.md §11` step 4.
**Acceptance:** `release-notes.md` holds no `STC-46 INTERIM NOTES`; `python3 tools/release/resolve_release_notes.py
--repo-root .` prints its path.

### E7.3 — Architecture docs (opus)
`workflow-instruction.md §11` step 5: a new page `docs/architecture/rule-packs.md` and the pages for print and
saved characters.
**Acceptance:** the truth-up receipt and the claims critic's receipt are in `receipts.md §3`.

### E7.4 — Graphify, last (sonnet)
`workflow-instruction.md §11` step 6.
**Acceptance:** the graphify receipt is in `receipts.md §3`; the tree is clean and equals `origin/tranche-46`.

### E7.5 — PR, merge, watch the publish (fable; `gate`)
`workflow-instruction.md §11` steps 7 and 8.
**Acceptance:** the PR is merged; the `develop` run of `publish-tester-release.yml` is green on all three OSes.
