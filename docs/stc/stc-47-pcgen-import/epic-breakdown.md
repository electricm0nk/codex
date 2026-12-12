---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: epic-breakdown
date: 2026-12-06
status: authored, not launched — 58 cards (C 2, E0 6, E4 36, E5 5, E6 4, E7 5)
---

# STC-47 Epic Breakdown

One section per card, headed `### <id> — <title> (<tier>; cargo <scope>[; hub])`. The run script finds each card by
its heading, so no card shares a section. `kanban.md` holds the same 58 rows; its `Depends on`, `Lane` and `Tokens`
columns are the ones the script reads. Commands run from the repo root unless a card says otherwise. `S` is
`docs/stc/stc-45-abilities-feedback`; `P` is `docs/stc/stc-47-pcgen-import`.

## §0 Parallel/serial map

One row per card, in board order. **Parallel?** names the dependency that opens the card (`parallel_after` in the
planner's spine); "also waits on" names the others. A lane is one worktree and one writer
(`.worktrees/stc47-<lane>`, branch `stc47/<lane>`, build folder `$HOME/cargo-target/stc47-<lane>`; `decisions.md §3`
D-1). Inside a lane the script takes the first card, in lane order, whose dependencies are `complete`; lane order is a
priority, not a dependency. Cards of different lanes run at the same time. A token marked *(fold)* is not held by the
card: one `sonnet` agent holds it for the fold step only (`decisions.md §5.6`). A tier written "fable plan, opus" runs
a read-only planning step on `fable` before the main `opus` call.

| Epic / Cycle | Parallel? | Tier | Notes |
|---|---|---|---|
| C0 | no; first card | lead | lane `main` (1 of 11); Run A; cargo none; not dispatched; waits for the operator's go and the STC-46 shared list (§0 Cross-bundle) |
| C1 | yes-after-C0 | sonnet | lane `main` (2 of 11); Run A; cargo desktop (metadata only); token `gate` |
| E0.1 | yes-after-C0 | sonnet | lane `inst-a` (1 of 1); Run A; cargo none |
| E0.2 | yes-after-C0 | sonnet | lane `inst-b` (1 of 1); Run A; cargo none; local only (reads the samples) |
| E0.4 | yes-after-C0 | opus | lane `cmp` (1 of 6); Run A; cargo all; `diff` *(fold)* |
| E0.3 | yes-after-E0.4 | opus | lane `cmp` (2 of 6); Run A; cargo all; `diff` *(fold)*; local only (`PCG_PARITY_OUT`) |
| E0.P | yes-after-E0.3 | opus | lane `main` (3 of 11); Run A; cargo none; also waits on E0.1, E0.2 |
| E0.MC | yes-after-E0.P | fable | lane `main` (4 of 11); Run A; cargo all; also waits on C1, E0.1, E0.2, E0.3, E0.4 |
| E4.1 | yes-after-E0.MC | opus | lane `spells` (1 of 4); Run B; cargo all; token `data` |
| E4.2 | yes-after-E0.MC | opus | lane `mix` (1 of 1); Run B; cargo all; tokens `hub`, `gate`, `classcore` |
| E4.3 | yes-after-E0.MC | opus | lane `hubimport` (1 of 4); Run B; cargo desktop; token `adapter` |
| E4.4 | yes-after-E4.3 | fable plan, opus | lane `hubimport` (2 of 4); Run B; cargo desktop; token `hub`; also waits on E4.2 |
| E4.5 | yes-after-E4.4 | opus | lane `hubimport` (3 of 4); Run B; cargo desktop; writes one `generate_handler!` line |
| E4.9 | yes-after-E0.MC | opus | lane `ingest` (1 of 6); Run B; cargo all; token `map`; `diff` *(fold)* |
| E4.13n3 | yes-after-E4.9 | opus | lane `ingest` (2 of 6); Run B; cargo all; tokens `map`, `adapter`, `sheet`; `diff` *(fold)* |
| E4.6 | yes-after-E4.4 | opus | lane `ingest` (3 of 6); Run B; cargo all; token `map`; `diff` *(fold)* |
| E4.7 | yes-after-E0.MC | opus | lane `names` (1 of 1); Run B; cargo all; token `data`; `diff` *(fold)* |
| E4.8 | yes-after-E4.7 | opus | lane `ingest` (4 of 6); Run B; cargo root; token `map`; `diff` *(fold)* |
| E4.10 | yes-after-E0.MC | fable plan, opus | lane `books` (1 of 2); Run B; cargo root |
| E4.11 | yes-after-E4.10 | opus | lane `books` (2 of 2); Run B; cargo all; tokens `data`, `hub`; also waits on E4.7 |
| E4.12 | yes-after-E4.11 | opus | lane `hubimport` (4 of 4); Run B; cargo desktop; tokens `hub`, `print`; also waits on E4.4, E4.7, E4.9 |
| E5.1 | yes-after-E0.MC | fable plan, opus | lane `monster` (1 of 5); Run B; cargo all; tokens `data`, `hub`, `classcore`; also waits on E0.1 |
| E5.2 | yes-after-E5.1 | opus | lane `monster` (2 of 5); Run B; cargo all; tokens `adapter`, `classcore` |
| E5.3 | yes-after-E5.2 | opus | lane `monster` (3 of 5); Run B; cargo all; tokens `adapter`, `classcore`, `print` |
| E5.4 | yes-after-E5.3 | opus | lane `monster` (4 of 5); Run B; cargo all; tokens `data`, `map`, `classcore` |
| E5.MC | yes-after-E5.4 | fable | lane `monster` (5 of 5); Run B; cargo all; also waits on E0.1, E5.1, E5.2, E5.3 |
| E6.5 | yes-after-E0.MC | opus | lane `sf-sheet` (1 of 3); Run B; cargo desktop; `sfcensus` *(fold)* |
| E6.4b | yes-after-E6.5 | sonnet | lane `sf-sheet` (2 of 3); Run B; cargo desktop; `sfcensus` *(fold)* |
| E6.4a | yes-after-E0.MC | opus | lane `sf-drone` (1 of 1); Run B; cargo desktop; `sfcensus` *(fold)* |
| E6.MC | yes-after-E6.4a | fable | lane `sf-sheet` (3 of 3); Run B; cargo all; `sfcensus` *(fold)*; also waits on E6.4b, E6.5 |
| E4.13a | yes-after-E0.MC | opus | lane `cmp` (3 of 6); Run B; cargo all; `diff` *(fold)* |
| E4.13n2 | yes-after-E0.MC | opus | lane `skills` (1 of 2); Run B; cargo all; tokens `data`, `hub`; `diff` *(fold)* |
| E4.13n4 | yes-after-E0.MC | opus | lane `traits` (1 of 1); Run B; cargo root; token `data`; `diff` *(fold)*; also waits on E0.2 |
| E4.13b | yes-after-E4.13a | opus | lane `skills` (2 of 2); Run C; cargo all; tokens `hub`, `print`; `diff` *(fold)*; also waits on E4.13n2 |
| E4.13c | yes-after-E4.13a | opus | lane `engine` (1 of 7); Run C; cargo all; tokens `adapter`, `print`; `diff` *(fold)* |
| E4.13n1 | yes-after-E4.13c | fable plan, opus | lane `engine` (2 of 7); Run C; cargo all; tokens `hub`, `adapter`, `sheet`, `print`; `diff` *(fold)* |
| E4.13d | yes-after-E4.13b | opus | lane `engine` (3 of 7); Run C; cargo all; tokens `data`, `hub`; `diff` *(fold)*; also waits on E4.13c, E4.8 |
| E4.13e | yes-after-E4.13d | opus | lane `cmp` (4 of 6); Run C; cargo all; `diff` *(fold)*; also waits on E4.8, E4.13n3 |
| E4.13k | yes-after-E4.13d | opus | lane `engine` (4 of 7); Run C; cargo all; tokens `hub`, `map`, `adapter`, `classcore`; `diff` *(fold)*; also waits on E4.2, E4.13c, E4.13h |
| E4.13f | yes-after-E4.13e | opus | lane `engine` (5 of 7); Run C; cargo all; token `builds`; `diff` *(fold)*; also waits on E4.8, E4.13a, E4.13b, E4.13c, E4.13d, E4.13n1 |
| E4.13o | yes-after-E4.13f | opus | lane `engine` (6 of 7); Run C; cargo all; `diff` *(fold)*; starts with a read-only scout step |
| E4.13j | yes-after-E4.13k | opus | lane `engine` (7 of 7); Run C; cargo all; tokens `data`, `hub`, `adapter`, `classcore`; `diff` *(fold)*; also waits on E4.13b, E4.13c, E4.13d, E4.13i, E4.13n2 |
| E4.13h | yes-after-E4.13c | opus | lane `spells` (2 of 4); Run C; cargo all; tokens `map`, `classcore`, `print`; `diff` *(fold)*; also waits on E4.1, E4.2, E4.13a |
| E4.13p | yes-after-E4.13h | opus | lane `spells` (3 of 4); Run C; cargo all; token `map`; `diff` *(fold)*; starts with a read-only scout step |
| E4.13q | yes-after-E4.13k | opus | lane `spells` (4 of 4); Run C; cargo all; token `classcore`; `diff` *(fold)*; also waits on E4.13h; starts with a read-only scout step |
| E4.13i | yes-after-E4.13h | opus | lane `builds` (1 of 2); Run C; cargo all; tokens `hub`, `map`, `builds`; `diff` *(fold)*; also waits on E4.13a; local only (re-export) |
| E4.13g | yes-after-E4.13f | opus | lane `builds` (2 of 2); Run C; cargo all; tokens `hub`, `builds`; `diff` *(fold)*; also waits on E4.8, E4.13a, E4.13d |
| E4.13l1 | yes-after-E5.4 | opus | lane `cmp` (5 of 6); Run C; cargo all; `diff` *(fold)*; also waits on E4.4, E4.13e |
| E4.13l2 | yes-after-E6.4a | fable plan, opus | lane `ingest` (5 of 6); Run C; cargo all; token `map`; `diff` *(fold)*; also waits on E4.4 |
| E4.13m | yes-after-E4.13n3 | opus | lane `ingest` (6 of 6); Run C; cargo all; tokens `map`, `data`; `diff` *(fold)* |
| E4.13n5 | yes-after-E4.13j | sonnet | lane `cmp` (6 of 6); Run C; cargo all; `diff` *(fold)*; also waits on E4.13d, E4.13f, E4.13h |
| E4.13 | yes-after-E4.13n5 | fable | lane `main` (5 of 11); Run C; cargo all; also waits on every other E4.13 card and E4.7, E4.8, E4.9, E4.11; no code |
| E4.MC | yes-after-E4.13 | fable | lane `main` (6 of 11); Run C; cargo all; also waits on E4.1 – E4.12, E5.MC, E6.MC |
| E7.1 | yes-after-E4.MC | fable | lane `main` (7 of 11); Run D; cargo all (`verify.sh --release`); also waits on E0.MC, E5.MC, E6.MC |
| E7.2 | yes-after-E7.1 | sonnet | lane `main` (8 of 11); Run D; cargo none |
| E7.3 | yes-after-E7.2 | opus | lane `main` (9 of 11); Run D; cargo none |
| E7.4 | yes-after-E7.3 | sonnet | lane `main` (10 of 11); Run D; cargo none |
| E7.5 | yes-after-E7.4 | fable | lane `main` (11 of 12); Run D; cargo none; token `gate` |
| E7.6 | yes-after-E7.5 | sonnet | lane `main` (12 of 12); Run D; cargo none; added 2026-12-11 (`decisions.md §7.12`) |

17 lanes hold the 59 cards (58 at authoring; E7.6 added 2026-12-11): `main` 12, `cmp` 6, `ingest` 6, `engine` 7, `monster` 5, `spells` 4, `hubimport` 4,
`sf-sheet` 3, `books` 2, `skills` 2, `builds` 2, and one card each in `inst-a`, `inst-b`, `mix`, `names`, `sf-drone`,
`traits` (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/{gsub(/ /,"",$7); n[$7]++} END{for(k in n) print n[k], k}' kanban.md`, run in
`P`; the lane is field 7 of the board).

**Waves.** A wave is the set of cards that become ready together if every card of the wave before has closed. The
script does not wait for a wave to end: a card starts as soon as its own dependencies close. Re-derive the list in `P`
with this command (it reads `kanban.md`'s `Depends on` and `Lane` columns and applies the lane rule):

```
python3 -I -c "
R=[[c.strip() for c in l.split('|')[1:-1]] for l in open('kanban.md') if l[:3] in ('| C','| E')]
dep={r[0]:[x.strip() for x in r[4].split(',') if x.strip() not in ('—','')] for r in R}
done=set(); w=0
while len(done)<len(R):
    w+=1; busy=set(); s=[]
    for r in R:
        if r[0] not in done and r[5] not in busy and all(x in done for x in dep[r[0]]): s.append(r[0]); busy.add(r[5])
    print('Wave', w, len(s), ', '.join(s)); done|=set(s)
"
```

- **Wave 1:** C0, alone (the lead; not dispatched).
- **Wave 2:** C1, E0.1, E0.2 and E0.4 start together (4 lanes; only C1 holds a token, `gate`).
- **Wave 3:** E0.3 (after E0.4's fold, so the rows E0.4 adds get owners).
- **Wave 4:** E0.P.
- **Wave 5:** E0.MC (closes Run A).
- **Wave 6:** E4.1, E4.2, E4.3, E4.9, E4.7, E4.10, E5.1, E6.5, E6.4a, E4.13a, E4.13n2 and E4.13n4 are ready together
  (12 cards in 12 lanes; the widest wave). Eight start at once: E4.2, E4.3, E4.7, E4.9, E4.10, E4.13a, E6.4a, E6.5.
  The other four wait on a token: `data` goes E4.7 → E5.1 → E4.1 → E4.13n2 → E4.13n4, and `hub` goes E4.2 → E5.1 →
  E4.13n2 (the order of `spine.json` `token_priority`); `classcore` goes E4.2 → E5.1 (board order).
- **Wave 7:** E4.4, E4.13n3, E4.11, E5.2, E6.4b, E4.13b, E4.13c. Token order: `hub` E4.4 → E4.11 → E4.13b; `adapter`
  E4.13n3 → E5.2 → E4.13c (board order); `print` E4.13b → E4.13c (board order).
- **Wave 8:** E4.5, E4.6, E5.3, E6.MC, E4.13n1, E4.13h. Token order: `map` E4.6 → E4.13h; `adapter` E5.3 → E4.13n1;
  `print` E5.3 → E4.13n1 → E4.13h (board order); `classcore` E5.3 → E4.13h.
- **Wave 9:** E4.8, E4.12, E5.4, E4.13p, E4.13i. Token order: `map` E4.8 → E5.4 → E4.13i → E4.13p; `hub` E4.12 →
  E4.13i.
- **Wave 10:** E5.MC, E4.13d, E4.13l2 start together.
- **Wave 11:** E4.13e, E4.13k, E4.13m. Token order: `map` E4.13k → E4.13m.
- **Wave 12:** E4.13f, E4.13q, E4.13l1 start together.
- **Wave 13:** E4.13o, E4.13g start together.
- **Wave 14:** E4.13j. **Wave 15:** E4.13n5. **Wave 16:** E4.13. **Wave 17:** E4.MC.
- **Waves 18 – 23:** E7.1, E7.2, E7.3, E7.4, E7.5, E7.6, one at a time (the closure order is binding).

The waves hold 1 + 4 + 1 + 1 + 1 + 12 + 7 + 6 + 5 + 3 + 3 + 3 + 2 + 1 × 10 = 59 cards. The command prints the count of
each wave as its third field; `| awk '{n+=$3} END{print n}'` after it prints 59.

**Build slots, not agents, are the limit** (`decisions.md §5.2` – `§5.3`). At most 3 cargo processes on the box,
shared with STC-46 (D-20), plus one run on each of `test-01` and `test-02`, all through `scripts/run_tests.sh`: at most
5 test runs at once, box and guests together. A card spends most of its time reading and writing, not in cargo; it
takes a slot only while a cargo command runs. Read-only work (a scout step, a re-derive, the adversarial review) takes
no lane, no token and no slot.

**Runs** (`scope-draft.md §6`). A: C0, C1, E0. B: E4.1 – E4.12, E5, E6, E4.13a, E4.13n2, E4.13n3, E4.13n4. C: the
rest of E4.13, then E4.MC. D: E7. A run is a planning unit for the 7-day rule; the script dispatches on dependencies.
E0.P prices each run.

**Tokens** (`decisions.md §5.5`): `hub`, `adapter`, `sheet`, `map`, `classcore`, `data`, `print`, `builds`, `gate`
are held for the whole card; `diff` and `sfcensus` are held by the fold step only. Appended files are not tokens
(`decisions.md §5.8`).

**Every card also writes** its receipt `P/artifacts/<epic>/<card>_cycle_receipt.md`, its closure listing
`P/artifacts/<epic>/<card>/files_you_own.txt`, its own `kanban.md` row and `progress.md` entry, and its retro events
through `scripts/retro.py` (`docs/retro/events/**`). These are not repeated under **Files** below.

**Cross-bundle.** STC-46 (`../stc-46-rule-packs/`) runs beside this package. Its Run 0 is in `develop`
(`git merge-base --is-ancestor 1d418a5b46 origin/develop` exits 0). It has written no file under `data/`:
`git diff --name-only origin/develop...origin/tranche-46 | awk '/^data\//{n++} END{print n+0, NR}'` printed `0 185`
at `origin/tranche-46` `dcaff8e28b` (`scope-draft.md §6`) and `0 198` at `e3b1a6243a`, the local ref on 2026-12-06
when this file was written. C0 and every merge check run it again (`decisions.md §8.5`).

**The rule** (`decisions.md §8.1`). The second package to merge into `develop` rebases on `origin/develop`. Each
merge check (`*.MC`) runs `git merge-base --is-ancestor origin/tranche-46 origin/develop` and rebases `tranche-47` when
it exits 0. A generated file is made again after the rebase, never merged by hand.

**Shared files** (15 paths or path groups; `decisions.md §8.2`):

| File | STC-46 writes | STC-47 writes (card) | At the second merge |
|---|---|---|---|
| `apps/desktop/src-tauri/src/main.rs` (`generate_handler!`, `mod` lines) | its commands (E5) | one command (E4.5) | keep both lines |
| `docs/testing/test-inventory.tsv`, rendered `test-inventory.md` | rows added and changed | rows added (every card with a new test file) | keep both rows; `python3 scripts/test_inventory.py render`, then `check` |
| `scripts/slow-tier.tsv` | rows, if any | rows | keep both; `python3 scripts/slow_tier.py check` |
| `apps/desktop/scripts/ui-smoke/spec.json`, rendered `docs/testing/ui-smoke-inventory.md` | rows (E5) | rows (E4.2, E4.4, E4.5, E4.12, E6.5) | keep both; `node apps/desktop/scripts/ui-smoke/render-inventory.mjs` |
| `apps/desktop/src-tauri/src/print/**` | one pack layout entry (E6) | the Pathfinder blocks (token `print`: E4.12, E4.13b, E4.13c, E4.13h, E4.13n1, E5.3) | keep both |
| `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/Cargo.lock`, the root `Cargo.lock` | crates added (E2, E3, E5) | the version line (C1) | keep both; `cargo metadata --locked --format-version 1 >/dev/null` exits 0 in each workspace |
| `docs/stc/current-release.json` | its notes (E7.2) | its notes (C1, E7.2) | the package that merges last sets it; 0.47 never goes back to 0.46 (D-19) |
| `scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**` | E7.5 | C1, E4.2, E7.5 (token `gate`) | each package holds its own `gate` token; keep both |
| `docs/architecture/**` | closure pages (E7.3) | C1 (`release-pipeline.md`), E7.3 | keep both |

**STC-46 owns, STC-47 reads only:** `scripts/name_term_guard.py`, `scripts/name_term_hashes.txt`,
`scripts/files_you_own.py`. STC-47 never edits the name guard or its folder list; the name control is a gate run by
every merge check (D-17).

**STC-47 writes none of:** `src/saved_character/mod.rs`, `apps/desktop/src/characterHub/LandingScreen.tsx`,
`README.md`, `crates/codex-pack/**`, `crates/formula-sheet/**`, `docs/packs/**`. No scout plan names the first two
(`grep -lE 'saved_character/mod|LandingScreen' $S/artifacts/epic_4/scout/*.md | awk 'END{print NR}'` prints 0, of 26
plans).

**Launch precondition (C0; `decisions.md §8.4`).** STC-46's own shared list (`../stc-46-rule-packs/epic-breakdown.md
§0`, "Cross-bundle") names neither `print/**` nor `spec.json`, and STC-46 stops when another package writes there.
STC-47 does not edit STC-46's files. The lead asks the STC-46 lead session to add both paths to its list, or the
operator rules. C0 does not pass until one of the two is recorded in `progress.md`.

## C — package and chores

### C0 — Launch: the preflight list, placeholders resolved, the workflow script, the run handle (lead; cargo none)
Run `workflow-instruction.md §1` (the preflight list) and paste every output into the receipt; resolve the
placeholders; write the run script from the board; record the run handle in `progress.md`. The lead does this card
itself; it is not dispatched. Two preconditions come first. (1) **The operator's go**, recorded in
`progress.md ## Operator replies`, accepting `decisions.md §3` or naming the defaults to change (`§7` was answered
on 2026-12-06; those answers are rulings, not the go). No go = no launch
(`scope-draft.md §7`). (2) **The STC-46 shared list** names `apps/desktop/src-tauri/src/print/**` and
`apps/desktop/scripts/ui-smoke/spec.json`, or the operator has ruled (§0 Cross-bundle). C0 writes each in
`progress.md` as one line: `OPERATOR GO: <date>` and `STC-46 SHARED LIST: <commit of their list, or the ruling>`.
The preflight list also covers: the lead tree is `.worktrees/tranche-47` and its unfiltered `git status --porcelain`
is empty; the oracle is at the pin (`bash scripts/verify.sh --local --only preflight-oracle`); `CODEX_SAMPLE_DIR` and
`CODEX_OPERATOR_PCG` are set or said to be unset; `df -h /` shows 24 G or more free; `git worktree list` with the
other bundles' trees named as exceptions; `scripts/run_tests.sh --usage`; one oracle stage through the door, to prove
the guest fetch; every dispatched card has a RED that exits non-zero (`artifacts/cycle_0/red_checks.tsv` and
`run_reds.py`, the STC-46 shape).
**Acceptance:**
```
cd docs/stc/stc-47-pcgen-import && grep -q '^OPERATOR GO: ' progress.md && grep -q '^STC-46 SHARED LIST: ' progress.md \
 && python3 -I artifacts/cycle_0/gen_workflow.py | grep -q ': 59 cards' \
 && test -z "$(awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js)" \
 && node artifacts/cycle_0/dry_run.mjs && python3 -I artifacts/cycle_0/run_reds.py >/dev/null && echo C0_OK
```
The placeholder grep (`grep -rn '<[a-z_ -]*>' . --include=*.md`, in `P`) lists only command or schema tokens and
deferred values with a named resolution point; the receipt holds its output and the §1 outputs.
**RED:** `test -f docs/stc/stc-47-pcgen-import/artifacts/cycle_0/workflow.js` exits 1.
**Files:** `P/artifacts/cycle_0/{gen_workflow.py, workflow.template.js, workflow.js, dry_run.mjs, red_checks.tsv,
run_reds.py, reds.json, C0_cycle_receipt.md}`; `P/progress.md` (`## Run handle`, the two lines above); `P/kanban.md`;
`P/README.md`; `P/technical-requirements.md` (the P-rows). Nothing under `apps/`, `src/`, `crates/`, `scripts/`,
`tests/`, `tools/`, `data/` or `.github/`.
**Depends on:** the operator's go and the STC-46 shared list. **Lane:** `main`. **Tokens:** none. **Run:** A.
**Does not cover:** the dry run uses a stand-in `agent()`; it proves the script parses, every call sets a model and a
`partial` card holds its dependants back. It does not prove a real agent obeys the prompt.

### C1 — Version 0.47.0 on every surface; every live retirement note says 0.48; the pointer and interim notes (sonnet; cargo desktop; hub)
Two string sweeps in one commit set. No code behaviour changes and no legacy wire value is removed (`decisions.md
§1.5`; DoD row 9).
**Part 1, version 0.47.0.** `apps/desktop/package.json`, `apps/desktop/package-lock.json` (both version lines),
`apps/desktop/src-tauri/tauri.conf.json`, `apps/desktop/src-tauri/Cargo.toml`, and the `codex-desktop` entry of
`apps/desktop/src-tauri/Cargo.lock` (edit by package name: other crates already carry `0.47.0`). The publish stamp
`VERSION="0.46.${GITHUB_RUN_NUMBER}"` at `.github/workflows/publish-tester-release.yml:129` (token `gate`). The anchor
`pkg.startsWith('0.46.')` and its message at `apps/desktop/src/release/buildVersionTriple.test.ts:79`. The build
label `0.46.0-test` in the 7 `FIXTURE_FILES` of `apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts`,
all under `apps/desktop/src/`: `testerWorkbench/loadTesterWorkbenchSurface.test.ts`,
`testerWorkbench/status/createWorkbenchStatus.test.ts`, `testSupport/makeSurface.ts`,
`operatorTriage/buildOperatorTriageDraft.test.ts`, `testerWorkbench/feedback/evidence/captureFeedbackEvidence.test.ts`,
`testerWorkbench/feedback/enhancement/composeEnhancementRequest.test.ts`,
`testerWorkbench/feedback/bug/composeBugReport.test.ts` (read from the list itself:
`awk '/FIXTURE_FILES/{f=1} f{print} f&&/\]/{exit}' apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts`).
`docs/stc/current-release.json` gets `"tranche": 47` and `notes_path` `docs/stc/stc-47-pcgen-import/release-notes.md`
(D-19). `P/release-notes.md` holds interim notes with the sentinel `STC-47 INTERIM NOTES` and every H2 section the
validator asks for, none empty (STC-46 needed a second commit for that, `da3c05e1bd`).
**Part 2, retirement notes to 0.48** (D-18). The 22 lines in 7 files of
`git grep -n -i -E 'retire in 0\.4[67]|0\.47 stops|until 0\.47' -- . ':!docs/stc' ':!docs/retro'`:
`scripts/package_name_guard.py` 6, `scripts/package_name_guard_baseline.json` 6, `scripts/release/write_release_manifest.py`
3, `scripts/tests/test_package_name_guard.py` 3, `docs/architecture/release-pipeline.md` 2,
`schemas/update/update-manifest.schema.json` 1, `schemas/update/channel-index.schema.json` 1 (count per file:
the same command `| awk -F: '{c[$1]++} END{for(k in c) print c[k], k}'`). Plus the comment "the shape 0.47 writes" at
`apps/desktop/src/update/parseUpdateManifest.test.ts:163`. With it the acceptance grep below prints 23 today. The two
schema lines change their description text only, not the schema shape. `docs/stc/**` and `docs/retro/**` keep their
history.
**Acceptance:**
```
test "$(node -p "require('./apps/desktop/package.json').version")" = 0.47.0 \
 && test "$(python3 tools/release/resolve_release_notes.py --repo-root .)" = docs/stc/stc-47-pcgen-import/release-notes.md \
 && test "$(git grep -n -i -E 'retire in 0\.4[67]|0\.47 stops|until 0\.47|shape 0\.47' -- . ':!docs/stc' ':!docs/retro' | awk 'END{print NR}')" = 0 \
 && diff <(git show 354fa5e310:scripts/package_name_guard.py | awk '/^LEGACY_WIRE_VALUES/{f=1;next} f&&/^}/{exit} f{split($0,a,"\""); print a[2]}') \
         <(awk '/^LEGACY_WIRE_VALUES/{f=1;next} f&&/^}/{exit} f{split($0,a,"\""); print a[2]}' scripts/package_name_guard.py) \
 && python3 -m unittest scripts/tests/test_package_name_guard.py \
 && python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-47-pcgen-import/release-notes.md \
 && (cd apps/desktop/src-tauri && cargo metadata --locked --format-version 1 >/dev/null) \
 && scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test' && echo C1_OK
```
The `diff` proves the six legacy wire values are still listed (6 keys today). The npm run is the whole desktop suite;
the receipt quotes its files-passed line (STC-46 saw 231 of 231).
**RED:** the version prints `0.46.0`; the resolver prints `docs/stc/stc-46-rule-packs/release-notes.md`; the grep
prints 23.
**Files** (a lead; closed with `scripts/files_you_own.py` before the first commit): the files named in Parts 1 and 2,
`docs/stc/current-release.json`, `P/release-notes.md`. The listing copies repo paths into a new file and this tree
does not yet hold STC-46's redaction fix (its E0.5); store counts only until it does.
**Depends on:** C0. **Lane:** `main`. **Tokens:** `gate`. **Run:** A.
**Does not cover:** the publish at run time (a real publish stamps `0.47.<run>`; E7.5 watches it); update files
already published keep the old label by design; `cargo metadata` resolves the lock file but builds nothing.

## E0 — instruments

### E0.1 — Census of monster classes, kit classes and races with racial hit dice in the pinned PCGen data (sonnet; cargo none)
Make the committed count DoD row 7 asks for. A new script `scripts/oracle_harness/monster_class_census.py` reads the
`*.lst` files under `$PCGEN_CORPUS_ROOT/pathfinder` (resolved the way the other scripts of `scripts/oracle_harness/`
resolve it; never a literal path) and writes `P/artifacts/epic_0/monster-kit-classes.tsv`, one row per distinct class
or race name: name, publisher folder, source file, `monster-typed` (a definition line whose `TYPE:` holds `Monster`),
`hidden` (`VISIBLE:NO`), `kit-granted` (a kit file's `CLASS:<name>` line with `LEVEL:`), `racial-hit-dice` (a race
line that carries `MONSTERCLASS`), `first-three` (Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane)). Two
denominators: all of `pathfinder/` and the first-party folder. The receipt states the predicate. Names and counts
only; no rule text. A scout count, not this card's answer: 310 distinct class names in all of `pathfinder/`, 54 of
them monster-typed (`grep -rhE --include=*.lst '^CLASS:' "$PCGEN_CORPUS_ROOT/pathfinder" | awk -F'\t'
'{n=$1; a[n]=1; if($0~/TYPE:[^\t]*Monster/)m[n]=1} END{for(k in a)T++; for(k in m)M++; print T, M}'`; the planner's
digest, not re-run here).
**Acceptance:**
```
python3 scripts/oracle_harness/monster_class_census.py --check && python3 -m unittest scripts/tests/test_monster_class_census.py \
 && python3 scripts/test_inventory.py check && echo E0_1_OK
```
`--check` exits 0 only when the TSV equals a fresh run, and prints `monster-typed=<n> kit-granted=<n>
racial-hit-dice=<n> either=<n> first-three=3 of <n>` for each denominator. The receipt holds a second count by an
independent `awk` over the same `.lst` files that agrees. The unit test prints `Ran N tests` with N > 0 and holds a
fault test: a planted `TYPE:Monster` class line is counted; `Monsters` in a comment is not.
**RED:** `test -f scripts/oracle_harness/monster_class_census.py` exits 1.
**Files:** `scripts/oracle_harness/monster_class_census.py`, `scripts/tests/test_monster_class_census.py` (with its
row in `docs/testing/test-inventory.tsv`, rendered), `P/artifacts/epic_0/monster-kit-classes.tsv`.
**Depends on:** C0. **Lane:** `inst-a`. **Tokens:** none. **Run:** A.
**Does not cover:** classes outside `pathfinder/` (`35e`, `3e`, `starfinder`); a class granted by a `.pcc` or a race
`ADD:` token, not a kit `CLASS:` line; a `TYPE:` set only through `.MOD`; names that differ only by case or spacing.
E7.1 files the classes past the first three, with this count and its command, in `../stc-48-intake.md`
(`scope-draft.md §5`).

### E0.2 — Census of the traits the test set names that our data lacks, each with its source book and whether we hold it (sonnet; cargo none)
Make the count ruling Q-E1.7-11 asks for (`decisions.md §2.10`). A `.pcg` names a trait on an
`ABILITY:Traits|<name>|` line. The 55 committed files name none (`awk 'FNR==1{f=0} /^ABILITY:[^|]*Trait/ && !f{n++;
f=1} END{print n+0}' tests/fixtures/pcg_characters/*/*.pcg` prints 0, of 55 files), so the population is the 55
committed files, the 38 local samples (`$CODEX_SAMPLE_DIR`) and the operator file (`$CODEX_OPERATOR_PCG`): 94 files.
A new script `scripts/oracle_harness/trait_census.py` lists the distinct trait names, asks whether our data holds a
record of that name (a lookup narrowed by path; a bare `git grep` over `data` ran past 120 s), finds the trait's source
book in the pinned PCGen data, and reads whether we hold that book from `$S/artifacts/epic_0/book-census.tsv`. It
writes `P/artifacts/epic_0/missing-traits.tsv`: one row per missing trait with a salted hash of the name, the source
book, `book held` yes or no, and the count of files that name it. **No trait name from a local sample enters the repo
or a receipt** (STC-45 E1.6; D-13). Chance Savior comes from the operator file and is already public in
`$S/progress.md`, so it may be named. A missing trait from a book we do not hold gets no record here (D-6); the row
says `ruling needed`.
**Acceptance:**
```
python3 scripts/oracle_harness/trait_census.py --samples "$CODEX_SAMPLE_DIR" --operator "$CODEX_OPERATOR_PCG" --check \
 && python3 -m unittest scripts/tests/test_trait_census.py && python3 scripts/test_inventory.py check && echo E0_2_OK
```
`--check` prints `traits named: <a> (distinct), held: <b>, missing: <c>, files read: 94 of 94` and exits 0 only when
`a = b + c` and the TSV equals a fresh run. With `CODEX_SAMPLE_DIR` unset it prints `skipped: CODEX_SAMPLE_DIR is not
set` and exits non-zero: never a silent pass. The receipt holds a second count of `a` by `awk` over the same files.
The unit test holds a fault test (a planted trait line our data lacks is counted as missing).
**RED:** `test -f scripts/oracle_harness/trait_census.py` exits 1.
**Files:** `scripts/oracle_harness/trait_census.py`, `scripts/tests/test_trait_census.py` (with its inventory row,
rendered), `P/artifacts/epic_0/missing-traits.tsv`.
**Depends on:** C0. **Lane:** `inst-b`. **Tokens:** none. **Run:** A. Local only: a guest has no samples.
**Does not cover:** a trait written other than on an `ABILITY:Traits|` line (racial trait lines are not campaign
traits; the receipt says which it counts); a trait our data holds under another spelling (the match folds case and
punctuation; the receipt counts the folded matches); files outside the 94. Feeds E4.13n4 (the one record, D-5).

### E0.4 — The comparison reads three shapes it skips today: a parameterised feat's parameter, a prepared caster's class list, a Starfinder weapon's proficiency part (opus; cargo all; hub)
The one card that may raise the committed difference count (`decisions.md §3` D-10). Both comparison readers name the
three shapes under "Does not cover" today: `crates/codex-ingest/tests/pcg_import_parity.rs` lines 30 – 36 (all
three; the names sit on lines 33 – 35) and `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` line 32 (the class list). The card makes the
comparison read each shape: `Spell Focus (Enchantment)` compares with its parameter, not as Spell Focus; a prepared
caster's class list compares, not only the spells it chose or prepared; a Starfinder weapon's category compares with
its proficiency part. Each reader's "Does not cover" list loses the shape it now reads. One failing test per shape
first, named by what it guards (a parameter that differs is a difference; a class-list spell that differs is a
difference; a proficiency part that differs is a difference). The card does not edit the lists: the `diff` fold
(`decisions.md §5.6`) runs both comparison tests once with `PCG_PARITY_OUT`, writes the two lists and the count, and
pushes. The receipt gives the count before (10,735: `cat tests/fixtures/pcg_characters/difference-count.txt`) and
after, with the command, and the rows added per shape.
**Acceptance:**
```
test "$(awk 'FNR<=40 && /parameterised feat|prepared caster.s class list|proficiency part of a Starfinder/' crates/codex-ingest/tests/pcg_import_parity.rs apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs | awk 'END{print NR}')" = 0 \
 && scripts/run_tests.sh -- cargo test --locked --no-fail-fast -p codex-ingest --test pcg_import_parity \
 && python3 scripts/slow_tier.py run desktop \
 && test "$(cat tests/fixtures/pcg_characters/difference-count.txt)" -ge 10735 && echo E0_4_OK
```
Both test runs print their `N passed` line with N > 0; zero tests is a fail.
**RED:** the first `awk` prints 4 today: lines 33 – 35 of the root reader and line 32 of the desktop reader, both in
the file's header comment (`FNR<=40`). Line 251 of the root reader, the doc comment of `feat_name`, also names the
parameterised feat; it describes the code this card changes and is rewritten with it, not counted by the gate.
**Files:** `crates/codex-ingest/tests/pcg_import_parity.rs`, `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`
(both rebased at each fold; `decisions.md §5.7`). The fold writes `tests/fixtures/pcg_characters/differences-sheet.tsv`,
`differences-import.tsv` and `difference-count.txt`.
**Depends on:** C0. **Lane:** `cmp`. **Tokens:** `diff` *(fold)*. **Run:** A.
**Does not cover:** PCGen prose; a value PCGen does not export; the operator's file (counted and printed, not held to
the committed number); the 38 local samples. The new rows have no owner until E0.3.

### E0.3 — The difference table re-derived at the base, with an owner card of this board for every row and a population file per card (opus; cargo all; hub)
The table (10,735 rows: `awk 'END{print NR-1}' $S/artifacts/epic_1/difference-table.tsv`) was written at STC-45 E1.7
and edited by later commits. Re-derive it at this package's base, after E0.4's fold, so every E4.13 card reads a
measured population (D-9). Steps, each with its output in the receipt: (1) run both comparison tests at the base with
`PCG_PARITY_OUT` set, on this box (the rows folder is written where the test runs), with this lane's own
`CARGO_TARGET_DIR`, deleted after; (2) the measured lists equal the committed lists (`LC_ALL=C sort` both and `diff`);
(3) copy `$S/artifacts/epic_1/e1.7/classify.py` to `P/artifacts/epic_0/e0.3/` and classify every row; a row no rule
takes stops the script; (4) re-point the owners (D-8): the 8 mechanisms closed STC-45 cards owned go to E4.13o
(weapon lines; 225 rows today: E3.13 177, E3.9 40, E3.4 8), E4.13p (item spells; E8.5, 153) and E4.13q (psionic
manifesting; E8.10, 111); E4.9's 6 rows go to E4.13d; E4.13l splits into E4.13l1 (`pf_goldielocks`, 381) and E4.13l2
(`sf_mechanic_drone`, 60); E4.13n splits into E4.13n1 – E4.13n5 by ruling (`decisions.md §2`); E0.4's new rows get an
E4.13 owner by mechanism. Today's counts: `awk -F'\t' 'NR==FNR{c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n) print
n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv` (21 owners, 72
mechanisms). (5) Write `populations.tsv`: `card`, `rows`, `mechanisms`, one row per owner card. An owner outside
E4.8 and the E4.13 cards is a stop: the card escalates (`blocked-escalated`) rather than widen the set.
**Acceptance:**
```
python3 -I scripts/oracle_harness/check_difference_table.py docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv \
   --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv \
   --board docs/stc/stc-47-pcgen-import/kanban.md | tail -1 | grep -q ': OK$' \
 && cd docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3 \
 && test "$(awk -F'\t' 'NR>1 && $2 !~ /^E4\.(8|13[a-km]|13[o-q]|13l[12]|13n[1-5])$/' mechanisms.tsv | awk 'END{print NR}')" = 0 \
 && test "$(awk -F'\t' 'NR==FNR{if(FNR>1)c[$2]=1; next} FNR>1{p[$1]=1} END{for(k in c) if(!(k in p)) n++; print n+0}' mechanisms.tsv populations.tsv)" = 0 \
 && echo E0_3_OK
```
The first line's row count equals `cat tests/fixtures/pcg_characters/difference-count.txt` (the check ties table to
lists). The second line: no owner is a closed STC-45 card, E4.9, E4.13l or E4.13n. The third: every owner card has a
population row. Both comparison tests printed their `N passed` lines in step 1.
**RED:** `test -f docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv` exits 1. The same check on
STC-45's table and board prints `10735 rows, 72 mechanisms, 21 cards: FAIL` today (`python3 -I
scripts/oracle_harness/check_difference_table.py $S/artifacts/epic_1/difference-table.tsv --lists
tests/fixtures/pcg_characters --mechanisms $S/artifacts/epic_1/e1.7/mechanisms.tsv --board $S/kanban.md | tail -1`).
**Files:** `P/artifacts/epic_0/difference-table.tsv` (STC-45's copy stays as history),
`P/artifacts/epic_0/e0.3/{classify.py, mechanisms.tsv, mechanism-counts.txt, populations.tsv, gates.txt}`. It edits no
comparison test and no committed list.
**Depends on:** E0.4. **Lane:** `cmp`. **Tokens:** `diff` *(fold)*. **Run:** A. Local only (`PCG_PARITY_OUT`).
**Does not cover:** the operator file and the 38 local samples (the gates run with `CODEX_OPERATOR_PCG` at a missing
path and `CODEX_SAMPLE_DIR` unset, as at E1.7); Pack B's game (no comparison exists); a mechanism name is a rule, not
proof of cause (STC-45 E1.7 "Does not cover" a – h apply unchanged).

### E0.P — The run plan: a measured projection, the E4.13 cards priced by rows, the 7-day rule (opus; cargo none)
Price the package from measurements before dispatch and say where a run could pass 7 days (standing rule: past 7
days, re-plan). Copy `$S/artifacts/epic_0/e0.p/project_runs.py` (its `--self-test` prints `self-test ok` today) to
`P/artifacts/epic_0/e0.p/` and re-point it: the package folder; the cost per cargo class from STC-45's latest measured
projection; E0.3's measured gate times; and the E4.13 rule from one cycle per card to **cost by rows**, read from
E0.3's `populations.tsv` (E4.13b alone holds 4,268 of 10,735 rows today, by the owner command of E0.3). The model: a
run's projection is the larger of its longest lane and its cargo slot-hours divided by 3. The plan names, per run, the
cards, lanes, tokens and the projection with its command; a table of cycles per E4.13 card (1 to 6) with the
break-even; and the rule that the first E4.13 card to close is the first measurement. E0.P may narrow the lane plan
with a measurement; it may not widen it (`decisions.md §5.10`).
**Acceptance:**
```
cd docs/stc/stc-47-pcgen-import && python3 -I artifacts/epic_0/e0.p/project_runs.py --self-test \
 && python3 -I artifacts/epic_0/e0.p/project_runs.py > artifacts/epic_0/e0.p/projection.txt \
 && test "$(awk '/^Run [ABCD]: .*(ok|passes 7 days at)/' artifacts/epic_0/e0.p/projection.txt | awk 'END{print NR}')" = 4 \
 && diff <(awk -F'|' '$2 ~ /^ (C|E)[0-9]/{gsub(/ /,"",$2); print $2}' kanban.md | LC_ALL=C sort) \
         <(awk -F'|' '$2 ~ /^ (C|E)[0-9]/{gsub(/ /,"",$2); print $2}' artifacts/epic_0/run-plan.md | LC_ALL=C sort) \
 && echo E0_P_OK
```
The `diff` proves every board card is in the plan's run table once, and no card is there that the board lacks.
**RED:** `test -f docs/stc/stc-47-pcgen-import/artifacts/epic_0/run-plan.md` exits 1.
**Files:** `P/artifacts/epic_0/run-plan.md`, `P/artifacts/epic_0/e0.p/{project_runs.py, projection.txt}`; a test for
the copy if its logic changes, with its inventory row.
**Depends on:** E0.1, E0.2, E0.3. **Lane:** `main`. **Tokens:** none. **Run:** A.
**Does not cover:** operator waits (a reply has no wall-time figure); STC-46's load on the shared guests and cargo
slots (the plan uses `scripts/run_tests.sh --usage` at the time it runs and says so).

### E0.MC — Merge check for Run A: re-verify, the full-verify baseline, the STC-46 fence, the name scan, the next run's projection (fable; cargo all)
Close Run A on the pushed branch (`git fetch origin` and `git rev-parse HEAD origin/tranche-47` agree). (a)
`python3 scripts/retro.py summary --since <launch date> --json`; fold the counts and any key that fired more than
once into the receipt; a key past two firings becomes a check that exits non-zero in the next card that touches its
area (`AGENTS.md` rule 8). (b) Run again the acceptance commands of C1, E0.1, E0.2, E0.4, E0.3 and E0.P. (c) **The
baseline:** one full verify through the door (`bash scripts/verify.sh`, which enters the door itself), its log in
`P/artifacts/epic_0/e0.mc/verify_full.log`, and `baseline.md` with every stage's result line and every
`test result: FAILED` line attributed to its suite by name. The later merge checks compare against it. (d) **The
fence** (`decisions.md §8.1`, `§8.5`): the `data/` count of §0 Cross-bundle again; if `tranche-46` has merged
(`git merge-base --is-ancestor origin/tranche-46 origin/develop` exits 0), rebase `tranche-47` on `origin/develop`, keep
both rows of every shared file, make each rendered file again, push (fetch, rebase, push; never force). (e) **The name
scan** (D-17). (f) The epic report in `progress.md` and a dated "re-measured" block in `run-plan.md` with Run B's
projection; a projection past 7 days stops Run B.
**Acceptance:**
```
cd docs/stc/stc-47-pcgen-import && grep -q '^RESULT: PASS$' artifacts/epic_0/e0.mc/verify_full.log \
 && test "$(awk '/test result: FAILED/{n++} END{print n+0}' artifacts/epic_0/e0.mc/verify_full.log)" = 0 \
 && test -s artifacts/epic_0/baseline.md && grep -q -i 're-measured' artifacts/epic_0/run-plan.md && cd ../../.. \
 && git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes \
 && python3 scripts/test_inventory.py check && echo E0_MC_OK
```
A `FAILED` line at the base is not caused by this package, but it is still a red stage: the card names its suite and
files it as a blocker; it never excuses it as environmental.
**RED:** `test -s docs/stc/stc-47-pcgen-import/artifacts/epic_0/baseline.md` exits 1.
**Files:** `P/artifacts/epic_0/baseline.md`, `P/artifacts/epic_0/e0.mc/verify_full.log`, `P/progress.md` (the epic
report), `P/artifacts/epic_0/run-plan.md` (the re-measured block). No `gate` file.
**Depends on:** C1, E0.1, E0.2, E0.3, E0.4, E0.P. **Lane:** `main`. **Tokens:** none. **Run:** A (closes it).
**Does not cover:** `verify.sh --release` (E7.1 runs it in the release check's own tree); the UI smoke and the
`linux-build-check` workflow (DoD row 10; E7.1 and E7.5).
## Epic 4 — the import

STC-45's Epic 4, moved here by the operator on 2026-12-05 (`../stc-45-abilities-feedback/decisions.md §15`). The
IDs are kept, so each card still matches its scout plan in `../stc-45-abilities-feedback/artifacts/epic_4/scout/`.
A scout plan is a lead, not evidence. It was made on `tranche-45`. The card reads each `path:line` again at its own
base. Line numbers below were read at `b7de7a56a5`. An acceptance is moved as written. Where a ruling of 2026-12-06
or a check at `b7de7a56a5` changes it, the card says "Changed from STC-45" and gives what and why.

Rules for every card of this epic:
- `S` in a command is `docs/stc/stc-45-abilities-feedback`. Commands run from the repo root.
- STC-45's instrument cards E0.6, E0.7, E0.8 and E0.9 are not cards of this board. Each card names the script.
- A card's difference rows come from E0.3's output, not from the moved text (`decisions.md` D-9).
- A card that moves the comparison does its fix in its lane and does not edit the lists. The fold step holds
  `diff` (`decisions.md §5.6`).
- An unruled scout question takes the default written on its card, flagged "Lead default" (D-14). Where a scout
  plan and an operator ruling disagree, the ruling wins (D-15).
- Every code card: RED first, seen to fail for its stated reason; a read-only adversarial review by a second `opus`
  agent; the four-check audit of `docs/governance/no-stub-mvp-doctrine.md`; the name scan on its own commits
  (D-17). A new test is named by what it guards and adds its row to `docs/testing/test-inventory.tsv`.
- A local sample is never named. Receipts give counts only (D-13).

### E4.1 — Class spell lists from every book we hold (opus; `data`)
Lane `spells`, Run B, after E0.MC. Cargo: all. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.1.md` (a lead, not evidence).
Every class's spell list becomes complete across the books we hold. Skald reads the Bard list plus the later books:
`unmet_skald_known_spell_conditions` (`src/rules_core/pilot_compute/class_bard_skald.rs:1980`) reads
`bard_spell_level` only (`:1996`). The lists are data under `data/rules_tables/`, written by script from a committed
map file (map, then apply), with the licence step (`cargo run --locked --bin rules_tables_package -- --write`, then
`--check`). The union of `casts_from_the_sorcerer_and_cleric_lists` (`src/rules_core/rules_catalog/class_spell_levels.rs:198`)
becomes one `class -> [lists]` table. Oracle stops being a special case (`class_oracle.rs:452`;
`character_ledger.rs` `spell_level_for_class`). Fix the census mirror first (`scripts/class_spell_census.py`: key
match, the trio union, `power_lists()`, the Hunter ceiling) and measure again. Never add a row to a table to force
the count. The Sorcerer/Cleric (Arcane) union keeps working; that class's chassis is E5's.
Population: 24,681 rows of 63,330 are `absent` for a book we hold on a `base` grant
(`awk -F'\t' '!/^#/ && NR>1 && $4=="absent" && $8!="none" && $9=="yes"{n++} END{print n}' $S/artifacts/epic_0/class-spell-lists.tsv`;
denominator `awk -F'\t' '!/^#/ && NR>1{n++} END{print n}'` on the same file).
**Lead defaults (D-14).** Q1: (a) `base`=`yes` only, the scout's stated default. Q2 (the bare-table rules that
refuse Advanced Race Guide rows; 389 rows, the scout's figure, estimate): (a) in this card, those rules call
`class_spell_level`. Q3: (a) the NPC, prestige and monster class lists are in this card; E5 owns the chassis, not
the lists. Q4: (a) the census drops a psionic discipline list that is no class of its book, as `power_lists()`
does. The scout states no default for Q2 and Q4; (a) is the lead's.
**Acceptance:** `python3 scripts/class_spell_census.py --out docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.1/class-spell-lists.tsv`,
then the population `awk` above on that file prints 0, and `--check` on it exits 0. A test proves the six spells
have their Bard level: Allegro 2, Blistering Invective 2, Chord of Shards 1, Compel Hostility 1, Masterwork
Transformation 2, Tap Inner Beauty 1. A Skald that knows Allegro with 2nd-level access has no "is not on the real
PF1 Bard spell list" line. Every pinned test the new rows move is updated with its reason (the scout names 12
per-table tests, 4 in `class_spell_levels.rs`, `golden_digests.txt`, `pi-sweep-baseline.tsv`).
*Changed from STC-45:* "E0.6's census" is now `scripts/class_spell_census.py` (STC-47 has no E0.6). "The six spells" of STC-45's text are now named: the file that holds them is a local sample (D-13).
**RED:** the six-spell test fails: `python3 -I -c "import json;r=json.load(open('data/rules_tables/crb/bard_spell_list/BARD_SPELL_LIST.json'))['rows'];print(len(r),[k for k,_ in r if k in ('Allegro','Tap Inner Beauty')])"`
prints `264 []`.
**Does not cover:** a grant with `base`=`no` (`SPELLLEVEL`, a `PRE` condition, `.COPY`). Adept has 67 such rows
(the scout's figure, estimate). The receipt states this width.

### E4.2 — Every class mix (opus; `hub`, `gate`, `classcore`)
Lane `mix`, Run B, after E0.MC. Cargo: all. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.2.md` (a lead, not evidence).
Each rejection reason is cleared for every class and level. *"There is no such thing as an unsupported mix"*
(operator, `../stc-45-abilities-feedback/decisions.md §9`). The prestige-alone rule stays
(`prestige_class.requires_base_class_levels`). It lives in `is_supported_multiclass_mix`
(`src/rules_core/pilot_compute/class_occult_and_psionic.rs:761`), so the function stays. `multiclass_member`
(`multiclass_fold.rs:183`) gets a new save source. Unchained classes read
`pu_class_chassis::class_chassis_resolve`, never `table_class_id` (that reads the core Rogue rows). The six prestige
classes read their good or poor save from their declaration line, not from the converted formula (the formula
gives +10 at 10th). `character_hub.rs` changes in tests only (`:21840`, the wire rewrite with
`CODEX_WRITE_F4C_WIRE=1`). The card updates the UI smoke row `level-up-fighter6-blockers-and-labels`
(`apps/desktop/scripts/ui-smoke/spec.json:873`) and re-renders the inventory.
Population: 892 rejected of 2,740 pairs. 752 are above the class's maximum level; 140 are within it (80
`save_shape.unknown`, 60 `save_shape.unrecognized`)
(`awk -F'\t' '!/^#/ && NR>1 && $8=="rejected"{print $9, $6}' $S/artifacts/epic_0/multiclass-members.tsv | sort | uniq -c`;
denominator: the same file, `awk -F'\t' '!/^#/ && NR>1' … | awk 'END{print NR}'` prints 2740).
**Lead defaults (D-14).** Q1: (A) "0 rejections" counts the 1,988 within-level pairs only
(`awk -F'\t' '!/^#/ && NR>1 && $6=="within"' $S/artifacts/epic_0/multiclass-members.tsv | awk 'END{print NR}'`). A
level the class does not have stays rejected. Q2: (B) a committed fixture made from the oracle by a script with
`--check` (precedent `tests/fixtures/rules_core/untabled-base-class-chassis.json`); no `data/` write. Q3 (Sentinel's
Fortitude: the oracle's two statements disagree) is a place where the printed rule and PCGen disagree. D-14 gives it
no default. The lead puts it to the operator before this card is dispatched.
**Acceptance:** the census test `every_census_class_at_levels_1_to_20_is_asked_whether_it_joins_a_two_class_mix`
(`multiclass_fold.rs:817`, slow, run by name) asserts 0 rejected `within` rows and passes. Its table, written with
`MULTICLASS_MEMBERS_OUT` to `docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.2/multiclass-members.tsv`, gives 0 for
`awk -F'\t' '!/^#/ && NR>1 && $6=="within" && $8=="rejected"' … | awk 'END{print NR}'` (140 today).
`is_supported_multiclass_mix` has no caller that refuses a level the class has.
`tests/class_levels/multiclass_totals_match_hand_worked_sheets.rs` gains rows, Fighter 6 plus each class that joins
now, that compute hit points, skill points and saves. The UI smoke row passes. `BASELINE_CENSUS_PRESTIGE_MIX_COMPUTED`
(68 at `scripts/verify-baselines.env:4479`) holds the measured value with its command.
*Changed from STC-45:* "E0.7's census prints 0 rejections" now counts within-level rows (Q1). "Or is removed" is
dropped: the function holds the prestige-alone rule. The end-to-end rows are added because "joins" is not
"computes".
**RED:** the census test with the new assert fails with 140 within-level rejections.
**Does not cover:** mixes of three or more classes; partners other than Fighter 1 (or Rogue 1 for the Fighter); the
classes outside `class_census::census()`.

### E4.3 — The worn-items refusal (opus; `adapter`)
Lane `hubimport`, Run B, after E0.MC. Cargo: desktop. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.3.md` (a lead, not evidence).
`worn_items_this_path_cannot_read` (`src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs:3307`; 2 callers,
`awk '/worn_items_this_path_cannot_read\(input, &mut unmet\)/{n++} END{print n}'` on that file) reaches the user only
together with another refusal. `resolve_unified_pilot_snapshot` (`apps/desktop/src-tauri/src/pf1_adapter.rs:805`)
returns the headless list early when `other_diagnostics_present` (`:817`; the return at `:823`). Prove that with a
test. Then the headless diagnostics that the corpus path supersedes never reach the user. The fix is one function:
drop the early return; take the `Ok` arm only when no other diagnostic stands; build the list from the second arm.
Do not filter the two ids: that also drops a real corpus refusal. Do not touch
`worn_items_this_path_cannot_read` or the headless receipt. The tests go in `pf1_adapter.rs`, not in
`character_hub.rs`: this card holds `adapter`, not `hub`.
**Lead default:** none needed; the scout asks the operator nothing.
**Acceptance:** an import with worn magic items and one other refusal lists the other refusal and no "this path
holds no numbers" line. Two tests in `pf1_adapter.rs`: one on `resolve_unified_pilot_snapshot`, one through
`crate::character_hub::import_pcg_json`. Desktop crate tests pass at the widest scope, with
`python3 scripts/slow_tier.py run desktop` when an import test changed.
**RED:** take the worn Chain Shirt off first. `worn_items_this_path_cannot_read` returns early when one is worn, so
the test would pass for the wrong reason. Assert the "holds no numbers" text, not only `Err`. The other refusal is
one that E4.1 and E4.2 do not clear: not a later-book spell, not a class mix.
**Does not cover:** corpus refusals of another kind than the one in the test. When E4.4 lands, the import no longer
ends `Blocked` for an element refusal; E4.4's notes test then carries the import-level form.

### E4.4 — The import leaves out what the engine refuses, and lists it under Import Errors (opus, plan fable; `hub`)
Lane `hubimport`, Run B, after E4.3 and E4.2. Cargo: desktop. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.4.md` (a lead, not evidence).
STC-45 D-1. `import_pcg_json` (`apps/desktop/src-tauri/src/character_hub.rs:8977`) removes the character folder
unless the result is `Saved`. New: when `resolve_unified_pilot_snapshot` returns claim-blocking diagnostics, the
import removes each named element (a spell, an item, a feat, a class feature pick) from the request, records it,
and tries again, until the character computes. A class level is never removed: a class the engine cannot compute
is E4.2's defect, or E5's. The record becomes an `## Import Errors` section in `bio.notes`, one line per thing:
what, and why, in plain words. A line never holds the character's name or notes (STC-45 D-6), so E4.5 can send it
as it is. `PcgImportReportDto` (`:8831`) gains `import_errors` with `#[serde(default)]`: the converter writes no
such field. `LoadCharacterScreen.tsx` `handleImportPcgen` (`:406`) shows "Imported with N errors" and opens the
sheet; today `:424` and `:448` print "Import failed".
The loop removes every element a diagnostic names (one Skald line names several, joined by `; `). It runs more than
one round: corpus blockers show only after the headless list is gone. It stops cleanly when no element is named
(Starfinder returns one `Blocked` shape). A removed item also leaves `extras.equipment_sets`. It does not filter
E4.3's two ids again. Three tests stay as they are: the two slow sidecar tests near `:21329` and `:21367`, and
`:22409` (the JSON import path).
**Plan step (fable).** Measure first. Run the 38 local samples and list each claim-blocking line and whether it
quotes an element id. E1.6 saw 8 of 38 not saved and 34 claim-blocking lines, at an older commit (estimate, not run
again here). If most lines quote no id, a loop that matches the message cannot meet the acceptance. The plan
returns that before any code.
**New test** (DoD row 2): `every_committed_character_imports_with_no_import_errors`, over the 62 builds. Its
`STILL_REFUSED` list holds the two files refused today, `pf_goldielocks` and `sf_mechanic_drone`
(`awk -F'\t' 'FNR>1 && $4 ~ /^refused/{print $1}' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv`
prints those two). E4.13l1 and E4.13l2 each strike their line. The last one removes the list and the word: DoD row
2's grep counts every line in `src` that holds `STILL_REFUSED`. The card adds the UI smoke row
`import-errors-section`.
**Lead default (D-14).** Scout Q1, a cap is over and no element is named: (a) the last pick in the file's order
goes, and its Import Errors line names it. Used only if the measure step finds such lines. Scout Q2 is answered by
the ruling of 2026-12-06, "Make both work" (`decisions.md §1.6`): no exception is stated.
**Acceptance:** the committed Skald fixture (`tests/fixtures/pcg_characters/skald/skald.pcg`) with one invented
spell put in `/characterInput/chosen/spellsSelected` imports, saves, and the notes hold one line for that spell.
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop every_committed_character_imports_with_no_import_errors -- --include-ignored`
passes with 2 lines in `STILL_REFUSED`. With `CODEX_SAMPLE_DIR` set (local only; unset fails, never passes),
`cargo test --locked --bin codex-desktop pcg_sample_dir_import::every -- --nocapture` passes and no sample ends in
"Import failed". The UI smoke row passes. `tests/fixtures/pcg_characters/difference-count.txt` does not move.
*Changed from STC-45:* "a file PCGen itself loads never ends in Import failed across the committed set and
`CODEX_SAMPLE_DIR`" is bounded to the named sets (D-12). For the committed set it is the new test, whose two
refused files close at E4.13l1 and E4.13l2 by the ruling "Make both work".
**RED:** the Skald test fails today: the import ends `Blocked` and saves nothing.
**Does not cover:** the Skald RED proves one element kind, a spell. Feats, traits, items, choice picks and cap-only
lines rest on the 38 local samples, which are not in the repo.

### E4.5 — The report prompt (opus)
Lane `hubimport`, Run B, after E4.4. Cargo: desktop. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.5.md` (a lead, not evidence).
After an import with errors, one prompt shows the exact text to send and asks. Yes calls `send_report`
(`apps/desktop/src-tauri/src/report_api.rs:152`; `routeReport`, `apps/desktop/src/feedback/reportRoute.ts:50`). The
body holds the error lines and the app and PCGen versions; never the character's name, biography, notes or the file
(STC-45 D-6). Never put `report.sourceFile` or a custom item id in it: either can carry the name. Print the PCGen
version only if it reads as a version. The body is built by a pure function in `report_api.rs`; a new command
`import_report_preview` joins `generate_handler!` in `main.rs` (shared with STC-46: keep both lines, `decisions.md
§8`). The prompt and its outcome finish before the sheet opens: E4.4 opens the sheet, which unmounts the screen.
Each of the 6 outcomes of `ReportOutcome` (`report_api.rs:35`: `Sent`, `Unavailable`, `Invalid`, `Rejected`,
`NoNetwork`, `TimedOut`; `awk '/pub enum ReportOutcome/{f=1;next} f&&/^}/{exit} f&&/^    [A-Z][A-Za-z]*/{n++} END{print n}' apps/desktop/src-tauri/src/report_api.rs`
prints 6) is shown as what it is. A build with no key says reports are not available (`NO_KEY_REASON`, `:14`).
Tests are named `import_report_*`. The card adds the UI smoke row `import-report-decline` and a small `.pcg` that
imports with one error, outside `tests/fixtures/pcg_characters/` (that folder is the comparison's set).
**Lead default:** none needed. The scout's three lead questions are settled by the spine: no `hub` (the privacy test
stays in `report_api.rs`); `report_api.rs`, `main.rs` and `boundary/sendReport.ts` are granted; the card commits its
own fixture.
**Acceptance:** a test builds the body for 500 error lines and the whole sent text, body and appended diagnostics,
is under 8,192 bytes (`MAX_BODY_BYTES`, `:12`). 500 plain lines are 23,389 bytes
(`python3 -I -c "print(len('\n'.join('Spell: Invented Spell %d — not in our books'%i for i in range(500)).encode()))"`),
so the cut "and N more" must fire. A second test uses lines with multi-byte characters. A test proves the name,
biography, notes and file name are absent. A test proves Yes sends exactly one report through `send_report`. Each of
the 6 outcomes and the no-key build show their own text. The UI smoke row declines and nothing is sent. Gate:
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop import_report_`, then
`RUN_DESKTOP_AGENT=g3 node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline` from
`apps/desktop`.
*Changed from STC-45:* 6 outcomes, not 5 (`Invalid` exists at `b7de7a56a5`). The limit covers the whole sent
text: `send_report_to` (`:78`) appends the diagnostics after the body, and the check is `>=` (`:79`). The approved
report is tested, for DoD row 3.
**RED:** the 500-line test fails: the body function does not exist.
**Does not cover:** the privacy test proves only the marker strings it tries, not every route of player text.

### E4.6 — Languages, biography and notes in their own fields (opus; `map`; fold `diff`)
Lane `ingest`, Run B, after E4.4. Cargo: all. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.6.md` (a lead, not evidence).
`BioWire` (`crates/codex-ingest/src/pcg_import/wire.rs:119`) gains `languages` and `biography`,
`#[serde(default)]`. `map.rs` `MAPPING` (LANGUAGE `:73`; the seven Biography kinds `:84-90`; NOTE `:106`) and
`close_biography` (`:1470`) stop making the "Languages" and "Biography" custom feats. `CharacterBioDto`
(`apps/desktop/src-tauri/src/character_hub.rs:8047-8077`) already has the fields; this card does not edit that file.
`AUTOSORTGEAR` gets a `MAPPING` row. Player text goes first in the notes. Each note is headed `## Note: <name>`, so a
note named "Import Errors" is never read as the error list (`pcg_sample_dir_import.rs:26`). An empty note is
skipped. `docs/architecture/pcg-import.md` changes its key table in the same commit (`fixtures_tests.rs:456` tests
it). The census table is made by `--output`, never edited by hand.
Population: 11 `custom-wrong` rows of 89, 732 lines
(`awk -F'\t' '$5=="custom-wrong"{n++;s+=$2} END{print n, s}' $S/artifacts/epic_0/pcg-line-routing.tsv`; denominator
`awk -F'\t' 'NR>1 && $5!=""{n++} END{print n}'` on the same file).
**Lead defaults (D-14).** Scout Q1, DOMAIN: (a) this card does it. It moves rules numbers; the 2 `pf_Cleric`
domain rows E4.13g owns may move, and the fold takes the lists again. Scout Q2 (Starfinder languages) and Q3 (a
Biography feat for the 15 short facts) default to keeping a custom feat. DoD row 4 forbids that, so those defaults
do not stand. A Starfinder file also writes `bio.languages`, and the Starfinder load reads it (`sf_adapter.rs:754`
sets `languages: Default::default()` today). The 15 short facts go into `bio.biography` as lines; their target
changes in `scripts/pcg_line_census.py`, with a `scripts/retro.py correction`.
**Acceptance:** `python3 -I scripts/pcg_line_census.py --check` exits 0 (local: it reads the 38 samples), and its
`--output` table is committed at `docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.6/pcg-line-routing.tsv`.
`scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_notes` passes. An import test reads
the languages on the sheet. A test proves that the import of a Pathfinder file and of a Starfinder file makes no
custom feat named "Languages" or "Biography".
*Changed from STC-45:* "E0.8's census prints 0 custom-wrong rows" is now `scripts/pcg_line_census.py --check`
(STC-47 has no E0.8). The no-custom-feat test is added: the census reads `MAPPING` text, not the converter's
output, so a census at 0 is not proof (DoD row 4).
**RED:** the desktop test in `apps/desktop/src-tauri/src/import_writes_equipment_sets.rs` fails: the languages are a
custom feat, not `bio.languages`.
**Does not cover:** player text in a committed `.pcg`: no file outside `data/corpus` holds such text (scout); the
proof is the RED and the oracle samples.

### E4.7 — Wrong record names (opus; `data`; fold `diff`)
Lane `names`, Run B, after E0.MC. Cargo: all. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.7.md` (a lead, not evidence).
From the equipment census list (a), fix each row's `name` in place by script from a committed map file,
`docs/stc/stc-47-pcgen-import/artifacts/epic_4/names-map.tsv` (table, key, old name, new name, kind). Address a row
by table, key and old name; refuse 0 or 2 matches (equipmod keys repeat). The two known: every potion named
"Potion"; the Darkwood Buckler named "Light Wooden Shield (Base)". The name is the base link:
`ir_converter.rs:825-829` reads a thin record's base item from a ` (Base)` name. So carry `BASEITEM` into the 198
`(Base)` corpus records first, and prove it on the buckler first. Templates are hidden by name
(`apps/desktop/src-tauri/src/equipment_catalog.rs:749`): the test becomes "no cost, and a `<key> (Base)` row
exists"; the Market's shown counts do not move (`apps/desktop/src-tauri/tests/market_counts.rs`). The corpus is never
regenerated; `gen_settled_corpus` writes `_settled/*.json` again. Keep every `APPROVED` row of
`src/rules_core/display_name.rs`. New strings pass the PI sweep (`bash scripts/verify.sh --quick`).
Population: 1,780 rows of 8,119 catalog rows served: 1,355 copy a base name, 111 are placeholders, 314 are equipmod
keys used as names (`awk 'NR>2{n++} END{print n}' $S/artifacts/epic_0/equipment-names.tsv` prints 1780; the split
is the file's own `# count` line).
**Lead defaults (D-14).** The scout states no default; the lead's are: Q1 (a) PCGen's name, a leading `|` dropped,
and the census learns that a `|`-led PCGen name matches without it. Q2 (a) the rules tables, the corpus and the
settled bundle, `BASEITEM` carried first (the printed sheet reads the settled bundle). Q3 yes:
`equipment_catalog.rs` and `tests/market_counts.rs` are granted.
**Acceptance:** `python3 -I scripts/equipment_name_census.py --out-dir docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.7`
prints `list (a): 0 rows`. A resolver test in `src/rules_core/equipment_resolver.rs` proves the potions and the
buckler carry their own names. With `CODEX_SAMPLE_DIR` set, the imported potions read "Potion of Cure Moderate
Wounds" ×2 and "Potion of Cure Light Wounds" ×4 (local; counts only in the receipt). `rules_tables_package --check`
and `gen_settled_corpus --check` exit 0; `git status` lists no `data/rules_tables` file outside the 7 tables of list
(a).
*Changed from STC-45:* "E0.9 list (a)" is now the script's list (a) line. `--check` exits 0 only when list (b) is
also clear, which is E4.8's; so this card reads the list (a) line. The committed resolver test is added: the
potion check reads a local sample.
**RED:** the resolver test fails: the settled corpus holds records named "Potion" and "Light Wooden Shield (Base)".
**Does not cover:** a saved character that holds an old name; the census reads catalog rows, not the print or the
saves. Four ids stop answering by name (the scout's emulation, estimate); no code holds them.

### E4.8 — Item matching (opus; `map`; fold `diff`)
Lane `ingest`, Run B, after E4.7. Cargo: root. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.8.md` (a lead, not evidence).
From the equipment census list (b): every `.pcg` item that is in our data under another name form matches
(`crates/codex-ingest/src/pcg_import/catalog.rs:200` `equipment_key`, `:46` `fold`; `map.rs:852` `read_item`):
PCGen's `Name (Variant)` forms, and customised items by their base and their added properties. One rule, two
implementations that agree: the importer, and the census mirror (`_undecorated`, `_classify`). The census never
matches through the PCGen index; the importer cannot read it. Do not drop a parenthesis that names the item: "any
parenthesis" gave 17 wrong matches in STC-45 (`Ring (Freedom of Movement)` → `Ring`). The `(Base)` rows' names go
into the fold map last; `equipment_key` stays exact. No alias table for the old game mode. Hard after E4.7: the shield
reaches its own row only after the rename (`awk -F'\t' '$2=="Shield (Heavy/Steel)"'` on E4.7's
`equipment-names.tsv` prints nothing).
Population: list (b) holds 1 row, 1 line, `in our data, not matched`
(`awk -F'\t' 'NR>2 && $1=="in our data, not matched"{n++; s+=$6+$7} END{print n" rows "s" lines"}' $S/artifacts/epic_0/equipment-unmatched.tsv`),
and 41 lines in 25 rows `in our data, matched to its base` (the same `awk` with that status). The comparison holds
120 rows of mechanism `item-kept-not-carried`, which names this card
(`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.8"' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
The census over the committed set reads all 892 `EQUIPNAME` lines as matched
(`python3 -I scripts/equipment_name_census.py --pcgen-data "$PCGEN_CORPUS_ROOT" --oracle-dir <empty dir> --sample-dir tests/fixtures/pcg_characters --out-dir <scratch>`).
So the mirror and the importer disagree on those 120 rows. Find why first.
**Lead default (D-14).** Scout Q1, (a), the scout's lean: the 41 lines are in this card. The base match prefers the
named row: a base row prints nothing.
**Acceptance:** `python3 -I scripts/equipment_name_census.py --out-dir docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.8 --check`
exits 0, and the same run lists 0 lines `in our data, matched to its base`. After the fold, no row of mechanism
`item-kept-not-carried` is in either difference list, and the two comparison tests pass.
`python3 -m unittest scripts/tests/test_equipment_name_census.py` passes.
*Changed from STC-45:* "list (b)" is now the script's (STC-47 has no E0.9). The base-match clause is added (Q1). The
120 difference rows are added: E1.7 gave them to this card, and the census does not see them.
**RED:** `pcg_import_fixtures_a_decorated_item_name_matches_the_record_it_names` in `fixtures_tests.rs` fails.
**Does not cover:** the census mirror agrees with the importer only on the lines read; a population of 1 census
line invites a special case, so the rule is tested on more than that line.

### E4.9 — A player's own item keeps its numbers (opus; `map`; fold `diff`)
Lane `ingest`, Run B, after E0.MC. Cargo: all. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.9.md` (a lead, not evidence).
`custom_item` (`crates/codex-ingest/src/pcg_import/map.rs:1126`) writes text only. An item PCGen holds that our data
lacks, or that the player made, keeps its armour or shield bonus as a custom bonus row the engine reads
(`apps/desktop/src-tauri/src/character_custom.rs:574` `apply_to_snapshot`, `:586` `apply_to_sheet`). It is listed
under "Import Errors" as "not in our books: kept as your own item". `CustomRecord`
(`crates/codex-ingest/src/pcg_import/wire.rs:167`) gains `bonuses`, `#[serde(default)]` and skipped when empty.
`custom_record` (`map.rs:1662`) sets it. `custom_item` reads `EQMOD` and `ALTEQMOD` (split on `.` first) through
`enhancement_key` (`:1822`). A weapon's `+N` stays text: `apply_to_sheet` would add it to every weapon. Never invent
a check-penalty target: `validate_custom` (`:297`) refuses it, and the whole `custom.json` restore fails. The whole
name (Q-E1.7-7, `MAX_NAME` 120 at `map.rs:179`) is E4.13n3's; it runs after this card on the same code.
The Import Errors section is E4.4's (not built at `b7de7a56a5`:
`grep -rn "Import Errors" crates/codex-ingest/src | awk 'END{print NR}'` prints 0).
**Lead defaults (D-14).** Scout Q1 is answered by D-8: the 6 rows E1.7 gave this card (mechanism
`armour-or-shield-bonus-of-an-item`) go to E4.13d. Scout Q2, (1): the check penalty and the damage of an own item
stay as text stat lines. No engine row exists for them; print the rule. The receipt says so.
**Acceptance:** an invented armour with a +3 armour bonus imports and the Defense tab's "AC by source" has its row.
A converter test in `crates/codex-ingest/tests/pcg_import_unmapped.rs` reads `bonuses` = `[{ac, Armor, 3}]` from the
new fixture `crates/codex-ingest/tests/fixtures/pcg_own_item.pcg`. A desktop test in
`apps/desktop/src-tauri/src/import_writes_equipment_sets.rs` reads the per-item row (`armor_class_bonus == Some(3)`),
the AC explanation row and the print block "Armor and Shields". The item's line is under Import Errors with the
words above. The comparison lists do not move: no committed character reaches this code (the equipment census over
the committed set prints `list (b): 0 lines not matched of 892`; command in E4.8).
*Changed from STC-45:* the body named the check penalty, weight, damage and slot as engine rows. The armour and
shield bonus are engine rows; the check penalty and damage are text (scout Q2 default). The acceptance itself is
unchanged.
**RED:** the converter test fails: `CustomRecord` has no `bonuses` field.
**Does not cover:** a real file's own item. The fixture is the only proof. A `.pcg` holds no base armour bonus
(PCGen writes only `EQMOD`, `WT`, `COST`), so an own +3 chainmail adds 3, not 9. A custom `Armor` bonus beside worn
catalog armour counts only by what it beats it by (`beside`).

### E4.10 — The path for a new Pathfinder book (opus, plan fable)
Lane `books`, Run B, after E0.MC. Cargo: root. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.10.md` (a lead, not evidence).
The pipeline cannot take a book today (`../stc-45-abilities-feedback/decisions.md §14`). Build the smallest path:
(a) one book table. `EXTRA_BOOK_DIRS` (`crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs:34`, 13 entries)
and the hand lists become one table. It keeps the per-system `BookRegistry` shape STC-46 made
(`src/rules_core/game_system.rs:172`), Pathfinder only, and holds today's 38 books exactly
(`ls -d data/sheet_rules/*/ | grep -v '/_' | awk 'END{print NR}'`), the one book of another publisher among them.
(b) an inventory producer in `scripts/` for books outside the frozen `docs/work-inventory.json`, on the model of the
Starfinder producer; it reads no `docs/stc/` file. `read_inventory` (`sheet_rule/mod.rs:106`) reads its output; with
0 added books nothing moves. (c) a Player Companion row in `docs/governance/license-matrix.md` and a §4 override in
`docs/governance/ogl-pi-blacklist.md` (appended files). (d) `scripts/book_onboarding_check.py` with its test: the
list of places a new book changes, held in its own table. Run
`cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check` before any edit (STC-46 changed
`convert.rs`, `pool_link.rs` and `mod.rs` in this range). Never `--write`. The path is generic: STC-48 item 2 uses it
for the books we lack. No detail of the two books (E4.11's) and no other publisher's row.
**Plan step (fable).** What a registration is (a list a new book must join) and what a mention is; where the table
lives (beside `system_books.rs`, not under `data/`: this card holds no `data`).
**Lead default (D-14).** Scout Q, (A), the scout's lean: one row for the Player Companion line with its shared
evidence; each book still gets its own row when it comes in. The line row is not a 38th book (the matrix pins
"of 37": `awk 'NR>=95 && NR<=131 && /^\| /' docs/governance/license-matrix.md | awk 'END{print NR}'` prints 37). The
checker is not a verify stage here (this card holds no `gate`); the receipt says so and names who runs it: E4.11
and STC-48.
**Acceptance:** `python3 scripts/book_onboarding_check.py <book>` (*new*, with a test) prints, for a book not yet in,
every pinned place it is missing from, and exits 1. `python3 -m unittest scripts/tests/test_book_onboarding_check.py`
passes. `sheet_rule_convert --check` exits 0 before and after. The checker runs on all 38 held books as a report;
the receipt explains each fault it prints (kind conditions: race books, gap tables keyed by book code).
*Changed from STC-45:* the two added lines (the `--check` before and after; the run on the 38 held books) come from
the check at `b7de7a56a5`: the book lists became `BookRegistry`, and STC-46 changed the converter.
**RED:** `ls scripts/book_onboarding_check.py` fails; the checker's test fails.
**Does not cover:** the checker's list is a floor. 57 source files name one held book
(`git grep -lw adventurers_guide -- '*.rs' '*.py' '*.sh' '*.ts' '*.tsx' ':!docs' ':!archived-tests' ':!data/corpus' ':!data/sheet_rules' | awk 'END{print NR}'`);
the receipt says how many of them the checker classes. E4.11 is its first real test.

### E4.11 — Adventurer's Armory 2 and Melee Tactics Toolbox (opus; `data`, `hub`)
Lane `books`, Run B, after E4.10 and E4.7. Cargo: all. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.11.md` (a lead, not evidence).
Bring both books in through E4.10's path, with the licence step and the 5th audit
(`cargo run --locked -p codex-ingest --bin declared_pi_shipping_audit`;
`bash scripts/verify.sh --only pi-sweep --only declared-pi-audit`), and any other book a test character needs: 0
(13 books are needed, 0 of them not held:
`awk -F'\t' 'NR>1 && $NF!="-" && $4=="none"' $S/artifacts/epic_0/book-census.tsv | awk 'END{print NR}'`). In PCGen
(columns `.MOD` rows, equipment, feats, spells, classes, races, class features): Adventurer's Armory 2 35, 160, 18,
6, 0, 4, 0; Melee Tactics Toolbox 1, 69, 31, 11, 0, 0, 26
(`awk -F'\t' '$3=="adventurers_armory_2"||$3=="melee_tactics_toolbox"' $S/artifacts/epic_0/book-census.tsv`). The
converter runs `--dump <dir>` to scratch; the card copies only the two books and the shared files it changed. Every
change under a book we already hold is explained in the receipt (`.MOD` rows reach existing classes). A new
`RuleSetId` breaks every exhaustive `match` in both workspaces: about 20 registration files move with it, and the
card lists them from a red build. The armour bonus reaches the AC only through
`data/corpus/<book>/_settled/equipment.json`: a gap table alone gives a green import and a wrong AC.
`cache_gen/equipment_gap.rs:178` `book_routing` needs an arm. Print what the record states; no proficiency
simulation. The desktop test (`apps/desktop/src-tauri/src/import_the_two_new_books.rs`) imports our own `.pcg`, kept
outside `tests/fixtures/pcg_characters/`, with the Spider-silk Bodysuit worn and the Estoc carried. The pinned feat
count `apps/desktop/src-tauri/src/character_hub.rs:18136` (2227) moves, so the card holds `hub`.
**Lead default (D-14).** STC-45 D-9 applies as written: AA2's record under a third-party copyright line is left out
and the line is named in the book's licence file. 0 records carry it
(`grep -c -i grub $PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/adventurers_armory_2/*.lst | awk -F: '{s+=$2} END{print s}'`
prints 0), so nothing is left out. If E4.10's checker asks for a `data/stubs/<book>.json`, its registry entry needs
the operator's own words: stop and ask.
**Acceptance:** `python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox` exits 0.
`python3 scripts/book_census.py --check` exits 0, and the census is committed with its per-book counts.
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop the_two_new_books_items_resolve` passes: both
items resolve to catalog keys, and the AC explanation rows carry the bodysuit's armour bonus. Every pinned count the
books move is updated with its command. `bash scripts/verify.sh --only corpus-bundle` passes.
`tests/fixtures/pcg_characters/difference-count.txt` does not move: no committed character uses either book
(`grep -l -i "Armory 2\|Melee Tactics\|Spider-silk\|Estoc" tests/fixtures/pcg_characters/*/*.pcg | awk 'END{print NR}'`
prints 0).
*Changed from STC-45:* the acceptance names the book census and the desktop test of DoD row 5. The difference-count
and corpus-bundle lines are added from the check at `b7de7a56a5`.
**RED:** E4.10's checker exits 1 for both books; the desktop test fails: neither item resolves.
**Does not cover:** the print of the bodysuit's bonus; the other books we lack (STC-48 item 2). The checker's list is
a floor (E4.10).

### E4.12 — The starter character of the operator's 2026-12-03 ruling (a drow two-weapon ranger), under its own name (opus; `hub`, `print`)
Lane `hubimport`, Run B, after E4.4, E4.7, E4.9 and E4.11. Cargo: desktop. Scout plan:
`../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.12.md` (a lead, not evidence).
Import the committed build of that character (STC-45 E1.5's file, in its build folder under
`tests/fixtures/pcg_characters/`). What does not come through is added with the Custom tab and the overrides, each
with its note. Add a `StarterSeed` (`starter_seeds()`, `apps/desktop/src-tauri/src/character_hub.rs:2671`); a seed
that does not compute is refused (`:2884-2896`). It needs a new `StarterBuild` variant (`:2536`): the Pathfinder
starter shape fixes the human race and has no feats or equipment. Its marker is the 7th (markers 4 to 6 are taken,
the adapter file in `apps/desktop/src-tauri/src/` that defines them, lines 425-427). The seed reads a committed JSON under `apps/desktop/src-tauri/src/`: the converter's
output with no `.pcg` quote and no fixture path. The converter is a dev-dependency, so it stays under `#[cfg(test)]`;
a drift test rewrites the JSON under an env var that its failure message names. The seed returns `Err` when
`report.warnings` is not empty. The character keeps its own name, in its seed and its display label: the operator
ruled Q-1 "Keep the name" on 2026-12-06 (`decisions.md §7.1`; D-4 overruled). The name stands in no file outside
the D-24 list, and the seed JSON's file name holds `starter` (D-24). Items in no set stay Not Carried (`decisions.md §2.8`, D-15): the scout's "Carried" figurine does not
stand. Counts that move from 3 to 4: `print/print_smoke.rs:288`, `pf_seed_render_hash.rs:34`. The wire
`tests/fixtures/desktop_wire/starter-seed-list-wire.json` is made again. `docs/architecture/persistence.md:5` and
`:279` change. The UI smoke row `load-restore-starter-characters` changes; a fourth Load row must break no click
target. Every test that seeds now imports a level-16 character with three classes: 45 call lines in
`character_hub.rs` (`awk '/seed_default_characters_at\(|restore_starter_characters_at\(/{n++} END{print n}'` on it).
Time them; a slow one gets its `scripts/slow-tier.tsv` row.
The exception in `docs/governance/ogl-pi-blacklist.md` (appended): the card writes it as STC-45's card says, for
this one name on this one starter character, citing the ruling of 2026-12-03 and the operator's answer of
2026-12-06 (`decisions.md §7.1`); the brand-name rule of 2026-12-05 stands for everything else; no copied text; not
a precedent.
Population: the build's rows, 168 on the sheet list and 7 on the import list (`awk -F'\t' '$1=="<build>"'` on each
list, then `awk 'END{print NR}'`; `<build>` is the build folder's name). All 175 have an owner card: E4.13b 72, f 18, g 14, d 14, i 13, c 11, e 8, a 8,
k 7, j 4, h 4, n 2 (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} $1=="<build>"{n[c[$5]]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`).
None is this card's.
**Lead defaults (D-14).** Scout Q1, (a): the card closes when the build's rows are unchanged by the seed and each
names its owner; the 0 is proved at E4.13. Q2, (a): the skill ranks stay unspent, as in the file. Q3, (a): the two
custom entries are text only, a name and a note. No custom entry stands in for a row that has an owner (an
Endurance feat, the drow spell-like abilities, the gear weights): it would count twice when the owner lands.
**Acceptance:** `cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop starter_seed` passes, with a
test that `restore_starter_characters` restores the starter, its custom entries and their notes, and its figurine
Not Carried. The receipt lists each custom entry and override with its note. The build's comparison rows are
unchanged by the seed, and each names its owner card. `grep -q -i 'starter character' docs/governance/ogl-pi-blacklist.md`
exits 0. `RUN_DESKTOP_AGENT=g6 node scripts/ui-smoke/run.mjs --only load-restore-starter-characters` passes from
`apps/desktop`. G-6's first three clauses pass: no file outside the D-24 list holds the name, the seed JSON holds
it, and the name guard exits 0 over the branch.
*Changed from STC-45:* the name. The lead default D-4 named the character by function; the operator overruled it
on 2026-12-06 (Q-1, "Keep the name"), so the card uses the name as STC-45's card did, bounded by D-24. "The
comparison for his file has 0 differences outside those entries" is now "rows unchanged by the seed, each with its
owner": all 175 rows belong to E4.13 cards that run later (scout Q1). The figurine is Not Carried (§2.8).
*Check at `b7de7a56a5`:* the name stands in 180 lines of 6 files
(`git grep -n -i 'drizzt\|do.urden' -- apps crates src data scripts tests | awk 'END{print NR}'`; files: the same
with `-l`). All 6 are under `tests/fixtures/pcg_characters/`: the build folder's 4 files, `named-builds.tsv` and the
two difference lists. D-24 allows that folder, so G-6's first clause prints 0 today; no card renames the build.
**RED:** the restore test fails: no seventh seed exists.
**Does not cover:** the comparison reads the raw import, not the seed (`pcg_import_parity_desktop.rs:386`), so the
custom block never reaches it.

### E4.13 — The difference table is clear: every row had an owner, every owner is complete, the committed count is 0 (fable)
Lane `main`, Run C, after E4.13a – E4.13q, E4.7, E4.8, E4.9 and E4.11. Cargo: all. No scout plan exists for this card.
No code. The population is E0.3's table, `artifacts/epic_0/difference-table.tsv`, taken again at the base with an
owner card of this board for every row (D-8). This card is `complete` when every row of that table had an owner,
every owner card is `complete`, and the committed count reads 0. Owners at authoring: E4.13a – E4.13q; E4.13o,
E4.13p and E4.13q take the 489 rows of the 8 mechanisms that closed STC-45 cards owned (weapon lines 225, item
spells 153, psionic manifesting 111); E4.8 keeps its 120 rows; E4.9's 6 rows go to E4.13d
(`awk -F'\t' 'NR==FNR{c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`;
the five STC-45 owners E3.13, E3.4, E3.9, E8.5 and E8.10 sum to 489). E0.4 may add rows; E0.3 gives them owners. A
rule difference stays only as a `ruled` row of `explained.tsv` or `explained_desktop.tsv`, and only for the seven
rulings Q-E1.7-2, -4, -6, -8, -9, -10 and Q-5c (D-11; Q-5c ruled 2026-12-06, `decisions.md §2.11`); its decision cell names its Q id and its section of
`decisions.md §2`. The two refused files close at E4.13l1 and E4.13l2, not by a `ruled` row (`decisions.md §1.6`).
The count is a measurement only when, at one commit, the committed number reads 0 and both comparison tests pass.
The card runs both comparison tests once at the merge head, then DoD row 1's gate.
Today: 10,735 rows (`cat tests/fixtures/pcg_characters/difference-count.txt`); 0 rows in the two ledgers
(`awk -F'\t' 'FNR>1' scripts/oracle_harness/pcg_import_parity/explained.tsv scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv | awk 'END{print NR}'`).
**Acceptance:** DoD row 1's gate (`acceptance-and-verification.md`) prints `G1_OK` at the merge head.
`python3 scripts/oracle_harness/check_difference_table.py docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md`
ends in `0 rows, 0 mechanisms, 0 cards: OK`. Every card in this card's `Depends on` is `complete` on the board. The
receipt copies the three shapes DoD row 1 leaves out (PCGen prose; a value PCGen does not export; the operator's own
file). Any other shape E0.4 finds not compared is a new card under E4.13 or a `blocked-escalated` entry asking the
operator for a ruling; it is never added to that list by a receipt.
*Changed from STC-45:* the population is E0.3's table, not STC-45's (D-9). The list of "known mechanisms" that named
closed STC-45 cards is gone (`decisions.md §4.7`, D-8). `ruled` rows are bound to the seven `ruled` rulings (D-11). Tier fable,
not opus: this card is a gate. STC-45's acceptance (`difference-count.txt` reads 0; the two comparison tests pass)
is inside DoD row 1's gate.
**RED:** `python3 -I scripts/oracle_harness/check_difference_table.py docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md | tail -1 | grep -q '0 rows, 0 mechanisms, 0 cards: OK'` fails today: E0.3's table does not exist yet.
**Does not cover:** a shape a player's file can hold that the 62 builds do not. The receipt says so (`AGENTS.md`
rule 7).
### E4.13a — The comparison reads the engine rows it skips

Tier `opus`; cargo all; lane `cmp`; run B; tokens `diff` (fold). **Depends on:** E0.MC.
Moved from STC-45 E4.13a. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13a.md` (made on
`tranche-45`; a lead, not evidence).

**Commands of this part.** They run from the repo root. `S`, `OWN` and the table are as in `scope-draft.md §2`.
`MECH <id>` prints a card's rows by mechanism and list:
`awk -F'\t' -v id=<id> 'NR==FNR{c[$1]=$2;next} FNR>1 && c[$5]==id {n[$5" "$6]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`.
Every figure below is at `b7de7a56a5`, of the table's 10,735 rows (`cat tests/fixtures/pcg_characters/difference-count.txt`).
A card reads its live population from `artifacts/epic_0/e0.3/populations.tsv` (card E0.3, `decisions.md` D-9), never
from these figures.

**Rules for every card of E4.13a – E4.13n5** (from `decisions.md §5.6`, D-8, D-10, D-11):
- The card makes its fix in its lane. It does not edit the lists, the count, the table or the owner map. The `diff`
  fold (one `sonnet` agent) runs both comparison tests once with `PCG_PARITY_OUT` and writes them.
- A row the fix brings up that still differs is a new row with a mechanism and an owner card of this board. It is
  never a pass. Only E0.4 may raise the committed count.
- A `ruled` row exists only for the seven `ruled` rulings of `decisions.md §2` (card E4.13n5 for the six of E1.7;
  card E4.13d for Q-5c, §2.11, D-25).

The comparison's view (`codex_view`, `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`) reads a fixed list
of engine rows. Read also: a special ability's row (`class_feature.*`, `race.*`, `multiclass.*`), the casting rows
STC-45 E8.7 and E8.8 added (`class_spell.<class>.total_spells_per_day`, `total_extracts_per_day`, `spell_save_dc`,
`spells_known`, `class_chassis.<class>.caster_level`), the race's senses row, STC-45 E3.3's
`combat.weapon_iterative_attack.<weapon>.<n>`, and a damage reduction row. Key PCGen's `Knowledge (Untrained)` line
and a dodge bonus the way Codex holds them. Skip a feat line with no name (sidecar,
`crates/codex-ingest/tests/pcg_import_parity.rs`). A row then read that differs is a new named row of the list, not
a pass.

**Population:** 659 rows (`OWN`, row `E4.13a`; STC-45's text said 656; STC-45 E3.14 added 3 thrown-line rows).
649 on the sheet list, 10 on the import list. By mechanism (`MECH E4.13a`): 425 special-ability-row-not-read, 147
casting-row-not-read, 36 vision-row-not-read, 31 iterative-attack-row-not-read, 10 pcgen-feat-line-with-no-name, 6
dodge-bonus-counted-in-the-misc-part, 2 untrained-knowledge-line, 2 damage-reduction-row-not-read.

**Lead defaults (D-14; the scout's own defaults, no ruling exists):**
- The 6 `dodge-bonus-counted-in-the-misc-part` rows go to E4.13c, which makes the Dodge part. The fold moves their
  owner.
- `Knowledge (Untrained)` reads as the total of a Knowledge skill with 0 ranks. E4.13b's 8 `knowledge` part rows
  follow this key.

**RED:** the sidecar test `pcgen_view("FEAT.0.NAME=\n", false)` holds no `feat.` key fails today. A slow desktop
test named by what it reads (abilities, casting, senses, iterative attacks, damage reduction) fails on three
committed builds. It asserts iterative attack `attack.0`: the engine's `.n` is PCGen's `attack.<n-1>`.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: a `ruled` row covers a row only for the seven `ruled` rulings of `decisions.md §2` (D-11). Why: the
operator's rulings of 2026-12-06 name those six, and no others.

**Does not cover:** psionic or two-word class keys, Starfinder, and two-weapon builds beyond the RED's three builds.
A folded-name match is not proof: read only `class_feature.`, `race.` and `multiclass.` ids, and report closure by
the list diff, not by the population.

### E4.13b — A skill's parts are engine rows

Tier `opus`; cargo all; lane `skills`; run C; tokens `hub`, `print`, `diff` (fold). **Depends on:** E4.13a, E4.13n2.
Moved from STC-45 E4.13b. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13b.md`.

PCGen exports each skill's ranks, ability modifier, misc bonus and armour-check flag; the engine emits
`skill.total.<skill>` only. Emit the parts as explanation rows (the ranks are in `skill_allocations` today) and read
them in the comparison. `misc` is computed once, in Rust (`value - ranks - ability_modifier`); the view and the print
never subtract it. The print's Skill Breakdown (`print/blocks/skills.rs`, `skills_breakdown`) reads the same rows,
so print and engine are one source. Before that edit, compare the rule package's ACHECK tag with the Str/Dex flag the
total uses, and keep the total's flag.

**Population:** 4,268 rows, all on the sheet list (`OWN`, row `E4.13b`; `MECH E4.13b`: one mechanism,
skill-parts-no-engine-row). Of these, 8 `knowledge` rows follow E4.13a's key, and 16 Craft, Perform and Profession
part rows close only after E4.13n2 makes one skill per specialty (scout figures, not re-run).

Changed from STC-45: the 16 specialty part rows close here. The scout planned to leave them open under a new
mechanism. Ruling Q-E1.7-3 (`decisions.md §2.2`) reverses that: E4.13n2 runs first, and this card's part rows cover
each specialty.

**RED:** a hub unit test gives a level-1 fighter 1 rank in Climb (`class_seeds::input_for(&fixture, "fighter", 1)`
and a `SkillAllocation`) and asserts `skill.ranks.climb` = 1. It fails today. A rank row that always says 0 would
clear most rank rows and look right, so the RED must put a rank in.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11). A part row of a skill that a Q-E1.7-8
or Q-E1.7-9 `ruled` row covers is E4.13n5's; this card names those rows in its receipt and does not count them as
cleared.

**Does not cover:** Starfinder skills; the import path of the three PCGen sample characters' `skill_allocations`;
item-granted ranks. The count does not fall by 4,268: parts that now read can differ (scout estimate about 197 new
rows), and each new row carries its root mechanism's owner, never this card.

### E4.13c — The parts of the totals are engine rows

Tier `opus`; cargo all; lane `engine`; run C; tokens `adapter`, `print`, `diff` (fold). **Depends on:** E4.13a.
Moved from STC-45 E4.13c. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13c.md`.

`ac.base`, `ac.dodge`, the misc part of each save, of the melee and ranged attack and of initiative, the character
level and the spell resistance are engine rows the comparison reads. `combat.rs` gets an `ArmorClassPart::Dodge`;
the three dodge terms leave Misc; the flat-footed twin follows. The level, save misc, initiative misc and attack misc
rows come from one pure function in `src/rules_core/pilot_compute/`. It reuses the level sum of
`skill_allocation.rs`, made visible, not a third copy. The base row's id stays outside `defense.armor_class.`, or the
"10 + sum" check breaks.

**Population:** 638 rows, all on the sheet list (`OWN`, row `E4.13c`). By mechanism (`MECH E4.13c`): 522
total-parts-no-engine-row, 116 level-and-spell-resistance-no-engine-row. With E4.13a's default the 6 dodge rows join
(644, if the fold moves them).

**Operator ruling Q-4 (`decisions.md §7.4`, 2026-12-06, "Yes, print it"):** the printed Armor Class box gets a
Dodge part, 8 parts not 7. Every Pathfinder seed's render hash moves (`pf_seed_render_hash.rs`), and the compatibility pin in
`apps/desktop/src-tauri/tests/old_save_loads_unchanged.rs` changes; the receipt says why.

**Lead defaults (D-14; the scout's defaults):**
- Spell resistance: read `sheet.resistances.spell_resistance` when the list has at most one entry. The 3 drow rows
  that print `6+TL` go to E4.13i.
- The 22 Bracers of Falcon's Aim ranged-misc rows go to E4.13j.

Ruling Q-E1.7-1 (`decisions.md §2.1`) makes the melee and ranged misc a character-wide term with no weapon. E4.13n1
changes the line after this card; this card's attack misc rows read the engine's misc, and E4.13n1 re-checks them.

**RED:** a root unit test: a fighter who holds the Dodge feat has an `ac.dodge` part of 1 and a Misc part of 0, and
the Armor Class has 8 parts. It fails today (`ALL: [ArmorClassPart; 7]`).

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11).

**Does not cover:** drow spell resistance, Starfinder (the sidecar compares `level` only), custom adds on imported
builds, and builds with more than two classes beyond the unit test. At most 54 of 58 `ac.dodge` rows can close by
the scout's reading of the table; that is an estimate, not an engine dump.

### E4.13d — Armour and shield lines, the check penalty and the speed in armour

Tier `opus`; cargo all; lane `engine`; run C; tokens `data`, `hub`, `diff` (fold). **Depends on:** E4.13b, E4.13c,
E4.8.
Moved from STC-45 E4.13d. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13d.md`.

The worn armour's and shield's lines (total AC, check penalty, max Dex, spell failure) and the character's own three
are engine rows. The check penalty the skills take equals PCGen's `ACCHECK` for mithral, darkwood, masterwork and
buckler items (16 builds differ by a constant). Armour and load slow the walk speed (10 builds). The record edits to
`data/corpus/core_rulebook/_settled/equipment.json` (Darkwood Buckler, Celestial Armor) are made by a script from a
committed map file, in place; the corpus is never made again. If `BASELINE_CORPUS_LITERAL_RECORDS` moves, the card
takes `gate` for that edit (spine note); re-read the line in `scripts/verify-baselines.env` first.

This card also clears the 6 rows E4.9 names but does not fix (D-8).

**Population:** 658 rows, all on the sheet list (`OWN`, row `E4.13d`), plus E4.9's 6. By mechanism
(`MECH E4.13d`): 536 armour-and-shield-lines-no-engine-row, 112 armour-check-penalty, 10 armour-or-load-slows-speed.

Ruling Q-E1.7-8 (`decisions.md §2.3`) keeps the armour check penalty applied to the skills it hits. This card must
not stop that on `sf_soldier`; its 3 rows are E4.13n5's.

**Operator ruling Q-5 (c) (`decisions.md §7.7`, 2026-12-06, "Codex's way, 30 ft"):** the fighter in heavy armour
moves 30 ft by the rulebook; PCGen prints 20 ft (2 rows, *scout*). The operator's yes is given, so the 2 rows do not
wait. They become `ruled` rows whose decision cell names `Q-5c, decisions.md §2.11`; this card writes them through
its fold (D-25), and E4.13n5 does not take them.

**Lead default, no scout default (returned to the lead as an open question):** `IgnoreEncumbrance` keeps today's
meaning: it admits a load over capacity and does not remove the load's check penalty, max-Dex cap or slowing. The
card reads PCGen's own Ignore Encumbrance first and writes what it found in the receipt.

**RED:** a root unit test in the `equipment_effects` tests: a Darkwood Buckler's check penalty is 0. A slow desktop
test reads the worn armour and shield lines and the check penalty. Both fail today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11); the 2 speed rows are the
Q-5c rulings (`decisions.md §2.11`).

**Does not cover:** Starfinder armour; a race that is never slowed; customised copies whose speed has no source
(the scout found none). The medium-load rows of three builds depend on E4.13e's weight; the two cards trade those
rows, and each receipt names them.

### E4.13e — Weights and the load

Tier `opus`; cargo all; lane `cmp`; run C; tokens `diff` (fold). **Depends on:** E4.13d, E4.8, E4.13n3.
Moved from STC-45 E4.13e. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13e.md`.

The carried weight, the load band and the three limits are engine rows; the import comparison reads a gear line's
weight on the Codex side (today it reads none, so every line differs).

**Population:** 1,305 rows (`OWN`, row `E4.13e`). By mechanism and list (`MECH E4.13e`): 1,015 gear-weight-not-read
(import list), 290 load-and-carried-weight-no-engine-row (sheet list). 4 of the gear-weight rows are
`pf_goldielocks` rows (`awk -F'\t' 'FNR>1 && $1=="pf_goldielocks"{n[$5]++} END{for(k in n) print n[k],k}' $S/artifacts/epic_1/difference-table.tsv`);
they are this card's, counted once, and they measure only when E4.13l1 makes the file import.

**Lead default (D-14; the scout's default):** "engine rows" for weight and load is a read of
`corpus_derived.encumbrance` in the comparison. No `hub` edit and nothing new for the player: the sheet already
prints these numbers from that computation. Weights keep their fractions; a record with no `WT:` stays absent, never
0.

Ruling Q-E1.7-7 (`decisions.md §2.5`) keeps a player-made item's whole name. A created item's weight key uses its
name, so this card runs after E4.13n3.

**RED:** a sidecar test: the comparison reads a gear line's weight on the Codex side for one committed build and it
equals PCGen's. It fails today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11).

**Does not cover:** Heavy and overload loads (no row has them); Small-size fractional limits; the 26 Starfinder bulk
rows, where the mapping of L to 0.1 is not proved. Emitting a weight for lines only Codex holds can add up to 35 new
rows (scout estimate); each gets an owner, or a `filter` arm skips it with the reason in the receipt.

### E4.13f — A weapon row names the item

Tier `opus`; cargo all; lane `engine`; run C; tokens `builds`, `diff` (fold). **Depends on:** E4.13a, E4.13b,
E4.13c, E4.13d, E4.13e, E4.13n1, E4.8.
Moved from STC-45 E4.13f. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13f.md`.

Codex's weapon rows name the base weapon; PCGen's line names the item (`Cold Iron Dagger`, `Keen Rapier`). The row
names the item the character holds, so the two match, and the base damage, category and multiplier are rows. The
druid build's hand conflict (PCGen prints N/A) is fixed in the build; the one unattributed attack row is attributed
first.

**Population:** 862 rows, all on the sheet list (`OWN`, row `E4.13f`). STC-45's text said 686; STC-45 E3.14 and
commit `dff82d5060` raised it. By mechanism (`MECH E4.13f`): 709 weapon-row-names-the-base-weapon, 147
weapon-line-parts-no-engine-row, 4 weapon-attack-total, 2 pcgen-prints-no-attack-for-a-weapon.

Ruling Q-E1.7-1 (`decisions.md §2.1`): each weapon line keeps its own number; the melee and ranged lines are
E4.13n1's. The Q-E1.7-4, -6 and -10 rows sit beside this card's `pf_Cleric` and `pf_Paladin` rows; they are
E4.13n5's, and this card does not rule them.

**Lead defaults:**
- The base damage, category and multiplier are rows per weapon kind in `src/rules_core` (`damage_total.rs`). A Small
  or overridden copy that then differs is a named row with an owner. No scout default exists; the lead takes this
  option because it is what the card says and the spine gives this card no `hub` token. Reading the print's facets
  instead does not do what the card says (`../stc-45-abilities-feedback/decisions.md §13`: every number the player reads is
  an engine row).
- PCGen's Power Attack line (8 rows, one PCGen sample character): no scout default and no ruling. A `ruled` row is
  barred (D-11). The lead puts it to the operator; until the reply the 8 rows stay open and the card is
  `blocked-escalated` on them.

**RED:** a test: a committed build's weapon row for a cold iron dagger is keyed by the item's name. It fails today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the population is 862, not 686 (HEAD check); the `ruled` escape holds only for the seven `ruled` rulings
(D-11).

**Does not cover:** Starfinder weapons; the alchemical-silver longsword and shifter rows, whose cause is not
established. 89 matched lines compare for the first time after the key fix: new value rows, not passes.

### E4.13g — Special abilities and granted feats the sheet lacks

Tier `opus`; cargo all; lane `builds`; run C; tokens `hub`, `builds`, `diff` (fold). **Depends on:** E4.13a, E4.13f,
E4.13d, E4.8.
Moved from STC-45 E4.13g. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13g.md`.

PCGen lists a special ability no engine row names, a proficiency or bonus feat a class grants, and damage reduction
from armour; the import lists feats under another name. Attribute by name form first (a mismatch reads as absent),
then emit a row per ability the character has. Dump `sheet_lines` first: many of the abilities may be on the sheet
already, and a second list of what `sheet_lines` prints is not a fix.

**Population:** 489 rows (`OWN`, row `E4.13g`; STC-45's text said 488; one crossbow row was relabelled). 419 on the
sheet list, 70 on the import list. By mechanism (`MECH E4.13g`): 415 special-ability-no-engine-row, 40
class-granted-proficiency-feats, 18 class-granted-bonus-feats, 13 feat-only-codex-holds, 3
damage-reduction-no-engine-row. E4.13a and E4.13f move rows into this card; run the population again after each.

**Lead defaults (D-14; the scout's defaults):**
- Granted feats the `.pcg` does not hold: the sidecar compares only feats the `.pcg` names; the desktop gate compares
  PCGen's whole FEAT list against the sheet's feat lines.
- The 13 feat-only-codex-holds rows: fix `make_build_characters.py` and export the 12 builds again
  (`$PCGEN_REPO_DIR`). Every row of those builds may move; the receipt gives moved and closed counts apart.
- PCGen's bookkeeping names (`*uncannydodgetracker`, `bonusfeats`, `skills`, `domains`) are not abilities. Bracers of
  Falcon's Aim become an engine effect by a `data/` edit to the record. This card takes `data` for that record only
  (spine note). E4.13f and E4.13j read the record and do not write it a second time.

**RED:** for each ability group, a test that the build that holds it has the row. Each fails today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the population is 489, not 488 (HEAD check); the `ruled` escape holds only for the seven `ruled` rulings
(D-11).

**Does not cover:** whether granted feats appear in `sheet_lines` (not dumped by the scout); whether a `MULT:YES`
feat needs `APPLIEDTO` to survive PCGen's export. Never add Improved Critical to the feats for the bracers, and never
import a granted feat as a selected feat.

### E4.13h — Casting numbers with no engine row

Tier `opus`; cargo all; lane `spells`; run C; tokens `map`, `classcore`, `print`, `diff` (fold). **Depends on:**
E4.13a, E4.13c, E4.1, E4.2.
Moved from STC-45 E4.13h. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13h.md`.

Spells per day for the spontaneous casters, the save DC per level, spells known, concentration, and a chosen spell's
own caster level, DC and uses are engine rows; the import holds the class spells PCGen holds (a wizard's cantrips,
an inquisitor's detect spells). The comparison reads only `class_chassis.<class>[.partial_caster]` per day and DC by
level today, so it is widened with the engine change (scout estimate: 144 rows need the wider read). A second
`class_chassis.<class>.caster_level` row for the paladin or ranger is never made.

**Population:** 360 rows (`OWN`, row `E4.13h`). 326 on the sheet list, 34 on the import list. By mechanism
(`MECH E4.13h`): 220 casting-no-engine-row, 106 per-spell-numbers-no-engine-row, 30 class-spell-not-imported, 4
spell-only-codex-holds.

**Operator ruling Q-5 (a) (`decisions.md §7.5`, 2026-12-06, "Engine row per spell"):** a chosen spell's own caster
level, DC, times and unit (the 106 rows, *scout*) are engine rows that print the rule.

**RED:** a test: a sorcerer at a committed build's level has a spells-per-day row for each spell level it casts,
read by the comparison. It fails today. Run the oracle fetch (`scripts/fetch-pcgen-oracle.sh`) before any value is
taken from `$PCGEN_CORPUS_ROOT`.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11). The 2 Q-E1.7-2 domain-slot rows sit
beside this card and are E4.13n5's.

**Does not cover:** a caster class with no committed build. Witch `-1` known and wizard `0.known = 21` are PCGen
conventions and are not emitted. When E4.13l1 makes `pf_goldielocks` import, its casting rows join this card's
mechanisms as new rows; the receipt of the later card counts them.

### E4.13i — Races: Tiefling, Aasimar, darkvision, spell-like abilities

Tier `opus`; cargo all; lane `builds`; run C; tokens `hub`, `map`, `builds`, `diff` (fold). **Depends on:** E4.13a,
E4.13h.
Moved from STC-45 E4.13i. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13i.md`.

PCGen's export of the four Tiefling and Aasimar builds shows no racial ability modifiers or skill bonuses, and Codex
applies them: find which side is wrong (the build's book set, or our record) and fix that side. Darkvision for the
non-core races and the racial spell-like abilities are engine rows, and the import holds them. The racial spell
reader reuses E4.13h's chosen-spell read. The new export needs `$PCGEN_REPO_DIR`.

**Population:** 178 rows (`OWN`, row `E4.13i`). 156 on the sheet list, 22 on the import list. By mechanism
(`MECH E4.13i`): 73 racial-spell-like-abilities, 71 tiefling-aasimar-ability-modifiers, 22 racial-spell-not-imported,
6 tiefling-aasimar-skill-bonus, 6 vision-no-engine-row. With E4.13c's default, 3 drow spell resistance rows join.

**Lead defaults (D-14; the scout's defaults):**
- The 22 racial-spell-not-imported rows: the sidecar skips the `Racial` book as it skips `Innate` and `Class`; the
  desktop gate's `spell.racial.*` rows prove the sheet holds them.
- The racial spell-like ability rows are engine rows in this card; showing them on the Spells tab is not this card.
- Vision: a senses row, and both readers of the Vision cell (`CharacterSheet.tsx`, `print/blocks/core.rs`) read it
  first and fall back to the roster, as they do for Minesight (the second reader's default; a row only the gate
  reads is the twin `AGENTS.md` warns of). This step needs the `sheet` and `print` tokens. The spine note gives
  this card `sheet` only if this question goes to the tile; it does, so the board row names `sheet` and `print`
  for this step.

**RED:** `scripts/tests/test_make_build_characters.py`: a Tiefling build carries its subrace ability line. It fails
today (`awk '/Subrace/{n++} END{print n+0}' scripts/oracle_harness/make_build_characters.py` prints 0).

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11).

**Does not cover:** a non-default subrace, other planar races, a race whose alternate trait replaces Vision or the
spell-like ability, at-will or constant spell-like abilities. The four builds will newly print vision, spell-like
and special ability lines; each new row gets an owner (E4.13g owns `special-ability-no-engine-row`).

### E4.13j — Worn items the totals miss

Tier `opus`; cargo all; lane `engine`; run C; tokens `data`, `hub`, `adapter`, `classcore`, `diff` (fold).
**Depends on:** E4.13b, E4.13c, E4.13d, E4.13i, E4.13k, E4.13n2.
Moved from STC-45 E4.13j. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13j.md`.

A worn item's skill bonus (Bracers of Falcon's Aim, 19 builds), natural armour stacking, an item's granted skill
ranks, and the AC misc, Dexterity and CMD rows whose cause E1.7 did not establish: attribute each first, then fix.
Step 1 is one desktop gate run with `PCG_PARITY_OUT`; the receipt writes each row's cause before any fix. Only
`EquippedActive` items count: a carried bracer adds nothing.

**Population:** 76 rows, all on the sheet list (`OWN`, row `E4.13j`). By mechanism (`MECH E4.13j`): 25
worn-item-skill-bonus, 18 natural-armour-bonus, 13 combat-maneuver-totals, 10 armour-class-misc-part, 5
armour-class-total-unattributed, 4 armour-class-dexterity-part, 1 item-granted-skill-ranks. With E4.13c's default,
22 ranged-misc rows join.

Ruling Q-E1.7-3 (`decisions.md §2.2`): a Circlet of Persuasion's Perform bonus applies to each Perform specialty
line the character holds. The scout's RED ("`skill:perform` +3 once") is written again after E4.13n2. Changed from
STC-45 (approach, not rows): one specialty per line, per the ruling.

**Operator ruling Q-5 (d) (`decisions.md §7.8`, 2026-12-06, "PCGen's way"):** the Cloak of the Manta Ray's
natural armour prints as the conditional line the sheet-rule package holds and is no longer added to the Armor Class. This reverses
AT-34-E3-003; the receipt says so. This is the card's one `data/` write besides the bracers (see E4.13g).

**Lead default, no scout default (returned to the lead as an open question):** a headband that grants ranks in a
skill chosen for the item (1 row, a PCGen sample character) gets a chosen-skill field on the saved equipment
selection and its picker. A `ruled` row is barred (D-11). The new saved shape carries an old-save test.

**RED:** a test: a worn Bracers of Falcon's Aim adds its bonus to the Perception total row; a carried one adds none.
It fails today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11).

**Does not cover:** other worn-item skill grants, other TEMPBONUS records, other attached modifiers. Accidental
agreement hides rows (a missing dodge part cancels the Manta Ray bonus on one build): re-run the gate after each
step, and fix the gunslinger's Dexterity cap and dodge in one commit.

### E4.13k — Class numbers

Tier `opus`; cargo all; lane `engine`; run C; tokens `hub`, `map`, `adapter`, `classcore`, `diff` (fold).
**Depends on:** E4.13c, E4.13d, E4.13h, E4.2.
Moved from STC-45 E4.13k. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13k.md`.

Multiclass base saves, the Unchained Monk's base attack and Will, the antipaladin's Charisma to saves, Uncanny Dodge
in flat-footed AC, Fast Movement, the dragon disciple's ability boost, Psionic Body's hit points. The four builds
with `~ Unchained Class` are remapped first, and the gate runs right after: every row of those four builds may move.
The dragon disciple's boost is the engine's; the import does not fold it into the scores.

**Population:** 49 rows, all on the sheet list (`OWN`, row `E4.13k`). By mechanism (`MECH E4.13k`): 24
base-save-bonus (22 multiclass, 2 unchained monk; scout split), 9 dragon-disciple-ability-boost, 7
uncanny-dodge-flat-footed, 3 antipaladin-charisma-to-saves, 3 class-speed-bonus, 2 base-attack-bonus, 1
psionic-body-hit-points.

**Operator ruling Q-5 (b) (`decisions.md §7.6`, 2026-12-06, "PCGen's way"):** the multiclass base save rounds each
class, then adds (the scout's option 1; 22 rows, *scout*). It changes Codex's recorded rule (SD-21 E7.29, SD-36
F3b), the tests that pin it, and `docs/architecture/rules-engine.md`; the receipt names each pinned test it changes.

**RED:** a test per group; the first: an Unchained Monk at a committed build's level has the full base attack bonus.
It fails today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11).

**Does not cover:** a build that mixes Unchained and core classes. Flat-footed AC has two twins and a custom sum:
change one and the sheet keeps the other. The unchained monk's CMD row moves with the base attack fix; E4.13j's
receipt records it as a move.

### E4.13l1 — pf_goldielocks imports and its rows clear

Tier `opus`; cargo all; lane `cmp`; run C; tokens `diff` (fold). **Depends on:** E5.4, E4.4, E4.13e.
Split from STC-45 E4.13l (`decisions.md §4.1`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13l.md`
(it serves E4.13l1 and E4.13l2; its options "drop the file" and "a `ruled` row" are barred by the ruling).

STC-45's text: `pf_goldielocks` (a monster) is refused, so every exported value differs; what remains after E4.4
needs the operator's ruling. The ruling of 2026-12-06 (`decisions.md §1.6`): **"Make both work."** The file stays in
the test set. It closes through the monster class work "and its race": E5.4 builds Sorcerer/Cleric (Arcane), the
Dragon racial class at 30 levels (8 from the race, 22 from the age kit) and the Gold Dragon race with its racial
traits (D-2; the operator ruled Q-2 "Yes, add it" on 2026-12-06, `decisions.md §7.2`). This card proves the file imports and computes, and strikes its line from the
`STILL_REFUSED` list of E4.4's committed-set import test.

**Population:** 381 rows, mechanism monster-character-refused (`MECH E4.13l`; the table still names the moved card;
by build:
`awk -F'\t' 'FNR>1 && $1=="pf_goldielocks"{n[$5" "$6]++} END{for(k in n) print n[k],k}' $S/artifacts/epic_1/difference-table.tsv`).
346 on the sheet list, 35 on the import list. The file's 4 gear-weight rows are E4.13e's.

**RED:** E4.4's committed-set import test with the `pf_goldielocks` line gone from `STILL_REFUSED` fails today.

**Acceptance:** 0 rows of `pf_goldielocks` in either committed difference list; the file imports with an empty
"Import Errors" section; its `STILL_REFUSED` line is gone; `difference-count.txt` is lowered by the rows removed; the
two comparison tests pass.
Changed from STC-45: no `ruled` row and no dropped file. Why: the operator's ruling "Make both work". A row the
import brings up that still differs is a new row with an owner, never a pass.

**Does not cover:** other monster races and kit classes (counted by E0.1, sized for a later package). The sheet half
(346 rows) closes only if the engine computes the monster, not only if the import accepts it. With the oracle
absent every sample skips and the gate passes with nothing proved: the receipt shows the oracle stage ran.

### E4.13l2 — A drone companion file imports onto its mechanic; the sf_mechanic_drone rows clear

Tier `opus`; plan step `fable`; cargo all; lane `ingest`; run C; tokens `map`, `diff` (fold). **Depends on:** E6.4a,
E4.4.
Split from STC-45 E4.13l (`decisions.md §4.1`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13l.md`.

STC-45's text: `sf_mechanic_drone` (a companion) is refused, so every exported value differs. The ruling of
2026-12-06 (`decisions.md §1.6`): **"Make both work"**; the file closes "when the import takes drone companion
files". D-7, ruled by the operator on 2026-12-06 (`decisions.md §7.3`, "Onto its mechanic"): a drone companion file
imports onto its mechanic, not as a character of its own. With no mechanic to take it, the import lists the drone under "Import Errors". This reverses,
for the import, the refusal "by design" at `crates/codex-ingest/src/pcg_import/map.rs` (the message "is a {kind}
file, a companion of", SD-42 `decisions.md §21` Q-A). The tests that pin the refusal,
`crates/codex-ingest/tests/sf_drone_companion.rs` and `pcg_import_sf.rs`, change with it; the receipt says so. E6.4a
gives the drone's picks their save keys first. The `fable` plan step lists every reader of the refusal before the
first edit.

**Population:** 60 rows, mechanism drone-file-refused, all on the import list
(`awk -F'\t' 'FNR>1 && $1=="sf_mechanic_drone"{n[$5" "$6]++} END{for(k in n) print n[k],k}' $S/artifacts/epic_1/difference-table.tsv`).

**RED:** a test imports `sf_mechanic_drone` onto its mechanic and reads the drone's values on the mechanic's sheet.
It fails today with the refusal message.

**Acceptance:** 0 rows of `sf_mechanic_drone` in either committed difference list; the file imports onto its
mechanic with an empty "Import Errors" section; a drone file with no mechanic lists the drone under "Import Errors"
(a test); its `STILL_REFUSED` line is gone; `difference-count.txt` is lowered by the rows removed; the two comparison
tests pass.
Changed from STC-45: no `ruled` row and no dropped file (the ruling), and the import takes the file (D-7).

**Does not cover:** a drone sheet of its own; companion kinds other than the drone; a mechanic's second AI.

### E4.13m — Starfinder names, bulk and credits

Tier `opus`; cargo all; lane `ingest`; run C; tokens `map`, `data`, `diff` (fold). **Depends on:** E4.13n3.
Moved from STC-45 E4.13m. Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13m.md`.

Class features, racial traits and theme benefits compare by name on both sides; the mechanic's bulk and credits
spent agree. Changed from STC-45: the text said "the name with its choice"; the scout found these are fixed grants
split into `#bonusN` sub-rows, not choices. PCGen's template is not edited. Part A (13 name rows) is mechanical; the
causes of the rest are measured by one run with `PCG_PARITY_OUT` before any fix. New data under
`data/starfinder-1e/sheet_rules/` is written by a script from a committed map, never by making the corpus again.

**Population:** 30 rows, all on the import list (`OWN`, row `E4.13m`). By mechanism (`MECH E4.13m`): 28
starfinder-ability-names, 2 starfinder-bulk-and-credits. By build: 27 `sf_mechanic`, 3 `sf_soldier`
(`awk -F'\t' 'NR==FNR{c[$1]=$2;next} FNR>1 && c[$5]=="E4.13m"{n[$1]++} END{for(k in n) print n[k],k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`).
Scout split by cause (not re-run): 13 name suffix, 10 mechanic tricks, 5 exocortex features, 2 bulk and credits.

Ruling Q-E1.7-7 (`decisions.md §2.5`): the bulk and credits rows may come from the cut player-made name. E4.13n3
runs first; this card measures the 2 rows again after it.

**RED:** a sidecar test: a mechanic's class feature with a `#bonusN` sub-row compares by its name and is held. It
fails today.

**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by
a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the `ruled` escape holds only for the seven `ruled` rulings (D-11).

**Does not cover:** the app prints one line per `#bonusN` sub-row, so "held" is not "printed under PCGen's name";
the two Starfinder builds are all this card is measured against.

### E4.13n1 — Q-E1.7-1: the melee and ranged attack lines are base attack + ability + size, with every iterative attack

Tier `opus`; plan step `fable`; cargo all; lane `engine`; run C; tokens `hub`, `adapter`, `sheet`, `print`, `diff`
(fold). **Depends on:** E4.13c.
Split from STC-45 E4.13n (`decisions.md §4.2`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13n.md`
(it serves E4.13n1 – E4.13n5; its verdict "cannot start, no replies" is overtaken: all ten replies are in).

STC-45's text: seven `codex-rule` rules, three `oracle-departs` rules and one trait number were put to the operator
by E1.7 (Q-E1.7-1 to Q-E1.7-11); apply each reply as a `ruled` row or the fix the reply asks for. The operator ruled
all ten on 2026-12-06 (`../stc-47-intake.md` item 9; quoted in `decisions.md §2`). Q-E1.7-5 was mooted by STC-45
E3.15. The card splits in five:

| Q id | Rows | List | Ruling (`decisions.md`) | Kind | Card |
|---|---|---|---|---|---|
| Q-E1.7-1 | 90 | sheet | PCGen's way: attack lines are base attack + ability + size, every iterative attack (§2.1) | fix | E4.13n1 |
| Q-E1.7-3 | 4 | sheet | one skill per specialty (§2.2) | fix | E4.13n2 |
| Q-E1.7-7 | 2 | import | keep the whole name; the sheet wraps it (§2.5) | fix | E4.13n3 |
| Q-E1.7-11 | 1 | sheet | add the Chance Savior trait record, +2 initiative (§2.10) | data | E4.13n4 |
| Q-E1.7-8 | 3 | import | Codex's way: the armour check penalty applies (§2.3) | `ruled` | E4.13n5 |
| Q-E1.7-2 | 2 | sheet | keep the domain slot apart (§2.4) | `ruled` | E4.13n5 |
| Q-E1.7-9 | 2 | import | Codex's way: the aeon stone's +2 insight applies (§2.6) | `ruled` | E4.13n5 |
| Q-E1.7-4 | 1 | sheet | Codex's way: a carried crossbow prints its two-handed attack (§2.7) | `ruled` | E4.13n5 |
| Q-E1.7-6 | 1 | import | Codex's way: items in no set stay Not Carried (§2.8) | `ruled` | E4.13n5 |
| Q-E1.7-10 | 1 | import | Codex's way: an item in both hands is 1 piece (§2.9) | `ruled` | E4.13n5 |

3 fixes, 1 data add, 6 `ruled` rows; 107 rows in all, 98 on the sheet list and 9 on the import list (`OWN`, row
`E4.13n`; `MECH E4.13n` gives each mechanism and list; mechanism names map to Q ids by
`awk -F'\t' '$2=="E4.13n"{print $1" | "$3}' $S/artifacts/epic_1/e1.7/mechanisms.tsv`). STC-45's text and the intake
said 112; STC-45 E3.15 removed 5. The six `ruled` rulings cover 10 rows (3+2+2+1+1+1). The seventh `ruled` ruling, Q-5c (`decisions.md §2.11`),
is E4.13d's, not this card's.

**This card: Q-E1.7-1.** The sheet's melee and ranged attack lines are base attack + ability + size, with no
weapon, and print every iterative attack (`+15/+10/+5`); each weapon line keeps its own number. Today
`combat.baseline_melee_attack_bonus` (`src/rules_core/pilot_compute/combat.rs`) is one number, the melee one with the
weapon in hand. The change reaches the engine, the adapter, the hub, the sheet and the print. The `fable` plan step
lists every surface that prints the figure first (the scout counted 43 files with `git grep -l`; the plan re-runs it)
and every test that reads it. STC-45 E3.3's `combat.weapon_iterative_attack.*` rows are the iterative base.

**Population:** 90 rows, mechanism baseline-attack-figure, all on the sheet list, over 53 builds: 50
`attack.melee`, 40 `attack.ranged`
(`awk -F'\t' '$5=="baseline-attack-figure"{b[$1]=1; v[$2]++} END{for(k in b)n++; print n; for(k in v) print v[k],k}' $S/artifacts/epic_1/difference-table.tsv`).

**RED:** a root test: a fighter whose base attack is +15 has a melee line of base attack + Strength + size with no
weapon term and three iterative attacks. It fails today.

**Acceptance:** none of the 90 rows is in either committed difference list; the sheet and the print show the line
with every iterative attack (a print test and a sheet test); each weapon line's number is unchanged (the existing
weapon tests pass); `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the ruling is a fix, so no `ruled` row covers these rows.

**Does not cover:** Starfinder attack lines; a build with no weapon in hand beyond the committed set.

### E4.13n2 — Q-E1.7-3: Craft, Perform and Profession are one skill per specialty

Tier `opus`; cargo all; lane `skills`; run B; tokens `data`, `hub`, `diff` (fold). **Depends on:** E0.MC.
Split from STC-45 E4.13n (`decisions.md §4.2`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13n.md`.

Ruling (`decisions.md §2.2`): Craft, Perform and Profession are one skill per specialty (Perform (Dance), Profession
(Cook), ...), each with its own ranks; the sheet prints a line for each one taken. The skill key changes in the
engine (`src/rules_core/skill_allocation.rs`), the import and `data/` (by script). This changes the saved skill
shape: an old save with one Perform skill loads (its ranks go to one specialty, named in the receipt), and a new
save round-trips. This card runs before E4.13b and decides 16 of its part rows.

**Population:** 4 rows, mechanism one-skill-per-craft-perform-profession, all on the sheet list: two PCGen sample
characters, 2 rows each
(`awk -F'\t' '$5=="one-skill-per-craft-perform-profession"{print $1, $2}' $S/artifacts/epic_1/difference-table.tsv`).

**RED:** a hub test: a character with ranks in Perform (Dance) and Perform (Sing) has two skill lines with their own
ranks. An old-save test loads a save with one Perform skill. The first fails today.

**Acceptance:** none of the 4 rows is in either committed difference list; the old-save test and the new-save round
trip pass; the sheet prints a line per specialty taken; `difference-count.txt` is lowered by the rows removed; the
two comparison tests pass.
Changed from STC-45: the ruling is a fix, so no `ruled` row covers these rows.

**Does not cover:** Knowledge specialties (the ruling names Craft, Perform and Profession only); Starfinder
Profession.

### E4.13n3 — Q-E1.7-7: a player-made item keeps its whole name; the sheet wraps it

Tier `opus`; cargo all; lane `ingest`; run B; tokens `map`, `adapter`, `sheet`, `print`, `diff` (fold; D-35). **Depends on:** E4.9.
Split from STC-45 E4.13n (`decisions.md §4.2`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13n.md`.

Ruling (`decisions.md §2.5`): a player-made item's name is not cut at 120 characters; the sheet wraps a long name.
The cut is `const MAX_NAME: usize = 120` in `crates/codex-ingest/src/pcg_import/map.rs`, used by `clipped(name,
MAX_NAME)` (`awk '/MAX_NAME/{print FNR": "$0}' crates/codex-ingest/src/pcg_import/map.rs` prints 2 lines). The
custom record path is E4.9's code, so this card runs after E4.9. The sheet (`CharacterSheet.tsx`) wraps the name.
The card checks the printed gear line with a print test first. If the print does not wrap, the change needs the
`print` token, which this card does not hold: it stops and escalates with the exact change.

**Population:** 2 rows, mechanism custom-name-cut-at-120-characters, on the import list, one Starfinder build
(`MECH E4.13n`).

**RED:** a `map.rs` test: a created item with a 150-character name keeps all 150 characters. It fails today.

**Acceptance:** none of the 2 rows is in either committed difference list; the sheet and the print show the whole
name, wrapped (a test each); `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.
Changed from STC-45: the ruling is a fix, so no `ruled` row covers these rows.

**Does not cover:** names of records from our own data; a name with no break point.

### E4.13n4 — Q-E1.7-11: the Chance Savior trait record, as a one-record exception

Tier `opus`; cargo root; lane `traits`; run B; tokens `data`, `diff` (fold). **Depends on:** E0.MC, E0.2.
Split from STC-45 E4.13n (`decisions.md §4.2`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13n.md`.

Ruling (`decisions.md §2.10`): the campaign trait Chance Savior enters our own data with its +2 initiative. Our data
holds no such record today (`grep -rl 'Chance Savior' data | awk 'END{print NR}'` prints 0). D-5: this is a
one-record exception, like E4.12's. The record is in our own words: the name and the +2 initiative, no copied text.
Before it writes, the card checks the licence matrix and the PI list; an unclear status ends the card
`blocked-escalated`. It adds a row to `docs/governance/ogl-pi-blacklist.md` (an appended file) and a test named for
the trait's initiative bonus. This overrides STC-42 `decisions.md §22` for this record only. D-6: a trait E0.2 finds
missing gets no record here; it goes to the intake.

**Population:** 1 row, mechanism trait-number-held-by-no-record, on the sheet list, one PCGen sample character
(`MECH E4.13n`).

**RED:** a root test: a character with the trait has +2 initiative from it. It fails today.

**Acceptance:** the row is not in either committed difference list; the record, its blacklist row and its test exist;
`difference-count.txt` is lowered by 1; the two comparison tests pass.
Changed from STC-45: the ruling adds data, so no `ruled` row covers the row.

**Does not cover:** other traits of books we do not hold (E0.2 counts them; D-6).

### E4.13n5 — The six ruled rows: Q-E1.7-2, -4, -6, -8, -9, -10

Tier `sonnet`; cargo all; lane `cmp`; run C; tokens `diff` (fold). **Depends on:** E4.13d, E4.13f, E4.13h, E4.13j.
Split from STC-45 E4.13n (`decisions.md §4.2`). Scout plan: `../stc-45-abilities-feedback/artifacts/epic_4/scout/E4.13n.md`.

Six rulings keep Codex's figure (`decisions.md §2.3`, `§2.4`, `§2.6` – `§2.9`; the table in E4.13n1). Each listed row
becomes a `ruled` row: the `why` cell is `ruled`, and the decision cell names its Q id and its section of
`decisions.md §2`, for example `Q-E1.7-8, decisions.md §2.3` (D-11). "oracle-departs" may stand in the decision text
only. One row per build and field, exact values, no `*`. No cell names a package or a `docs/stc/` path. Sheet-list
rows go to `explained_desktop.tsv`, import-list rows to `explained.tsv` (both in
`scripts/oracle_harness/pcg_import_parity/`; each holds only its header today:
`awk 'END{print NR}' scripts/oracle_harness/pcg_import_parity/explained.tsv` prints 1, the same for the other).
This card runs late: the rows sit beside rows E4.13d, f, h and j change, so it takes the exact values after them.

**Population:** 10 rows today (`MECH E4.13n`): 3 on the sheet list (Q-E1.7-2 domain-slot-counted-apart 2, Q-E1.7-4
carried-weapon-attack-as-if-wielded 1) and 7 on the import list (Q-E1.7-8 pcgen-omits-the-armour-check-penalty 3,
Q-E1.7-9 pcgen-omits-a-worn-item-skill-bonus 2, Q-E1.7-6 item-outside-the-equipment-set 1, Q-E1.7-10
pcgen-lists-a-both-hands-item-twice 1). The count is a figure, not a cap: rows are build × field and may move as
fixes land.

**RED:** the six mechanisms' rows are in the lists and the two ledgers are empty.

**Acceptance:** each row of the six mechanisms is gone from the lists and covered by a `ruled` row; no `ruled` row
names another Q id (DoD row 1's check:
`awk -F'\t' 'FNR>1 && $5=="ruled" && $6 !~ /(Q-E1\.7-(2|4|6|8|9|10)|Q-5c)([^0-9a-z]|$)|answer 1, decisions\.md §7\.11 \([A-Z]/' scripts/oracle_harness/pcg_import_parity/explained.tsv scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv | awk 'END{print NR}'`
prints 0; the Q-5c rows are E4.13d's, D-25); `difference-count.txt` is lowered by the rows removed; the two comparison tests pass with the oracle
present.
Changed from STC-45: `ruled` rows for these six only; the other four rulings are fixes or data (E4.13n1 – n4).
The operator's Q-5c ruling of 2026-12-06 adds a seventh `ruled` ruling; E4.13d writes its rows (D-25).

**Does not cover:** a `ruled` row is proved only by a run with the oracle that matches its exact values; without the
oracle every sample skips and a wrong row passes. The receipt shows the oracle stage ran.

**Commands of E4.13o – E4.13q.** These three cards are new (D-8; `decisions.md §4`, item 3). Their rows belong
today to closed STC-45 cards, so `MECH` and `OWN` do not name them until E0.3 re-points the owners. `OLD <ids>`
prints the rows by mechanism and list under the old owners:
`awk -F'\t' -v ids="<ids>" 'BEGIN{split(ids,a," ");for(i in a)w[a[i]]=1} NR==FNR{c[$1]=$2;next} FNR>1 && (c[$5] in w) {n[$5" "$6]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`.
`LEFT <id>` counts the rows of the committed lists whose build and field are a row of card `<id>` in E0.3's table
(`P=docs/stc/stc-47-pcgen-import/artifacts/epic_0`):
`awk -F'\t' -v id=<id> 'FILENAME~/mechanisms/{if(FNR>1&&$2==id)m[$1]=1;next} FILENAME~/difference-table/{if(FNR>1&&($5 in m))k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' $P/e0.3/mechanisms.tsv $P/difference-table.tsv tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'`.
The same command on STC-45's table and mechanism file, with the old owners in place of `id`, prints 225, 153 and 111
today. Each card reads its live population from `populations.tsv` (D-9). No scout plan exists for any of the three:
each starts with a read-only scout step that writes `P/artifacts/epic_4/<card>/scout.md` and closes the file list
with `scripts/files_you_own.py` before the first commit (the list below is a lead; `files_estimate` is true in
`spine.json`).

### E4.13o — Weapon lines no open card owned: a shield as a weapon line, a weapon with no Codex row, a second copy of a weapon, the damage ability

Tier `opus`; cargo all; lane `engine`; run C; tokens `diff` (fold). **Depends on:** E4.13f.
New card (D-8). No scout plan.

Each weapon line PCGen prints is a line the engine computes, with the same numbers. A shield used to bash prints as a
weapon line. A weapon with no Codex row gets its line from the engine, not from the import's copy. A second copy of
the same weapon is its own line. The damage line adds the ability the weapon uses. Every number is an engine row the
sheet and the print render; no surface re-derives it (`AGENTS.md`, "a magnitude is not wired until it moves on the
twin the player reads"). The rows came from STC-45 E3.13, E3.9 and E3.4, closed with rows left.

**Population:** 225 rows, all on the sheet list (`OLD "E3.13 E3.9 E3.4"`): 147 shield-as-a-weapon-line, 39
second-copy-of-a-weapon, 30 weapon-with-no-codex-row, 8 weapon-damage-ability, 1 iterative-attack-no-engine-row.
5 mechanisms.

**RED:** `LEFT E4.13o` prints 225 at the base. A slow desktop test: a committed build with a shield and a bash
attack has a weapon line for the shield, with PCGen's attack and damage. It fails today.

**Acceptance (one command).** `test "$(LEFT E4.13o)" = 0 && echo E4_13o_OK` prints `E4_13o_OK` after the fold;
`difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

**Files** (a lead; `files_you_own.py` closes it): `src/rules_core/damage_total.rs`,
`src/rules_core/pilot_compute_corpus.rs`, `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`,
`crates/codex-ingest/tests/pcg_import_parity.rs`.

**Does not cover:** Starfinder weapon lines; a weapon shape the 62 builds do not hold; two-weapon fighting beyond
the committed builds.

### E4.13p — Item spells: an item's spell is imported and its numbers agree

Tier `opus`; cargo all; lane `spells`; run C; tokens `map`, `diff` (fold). **Depends on:** E4.13h.
New card (D-8). No scout plan.

A spell an item holds (a wand, a scroll, a staff) is imported with the item, and its caster level, DC and uses are
engine rows the sheet prints. It reuses E4.13h's chosen-spell read. The rows came from STC-45 E8.5, closed with rows
left.

**Population:** 153 rows (`OLD E8.5`): 121 item-spell-numbers on the sheet list, 32 item-spell-not-imported on the
import list. 2 mechanisms.

**RED:** `LEFT E4.13p` prints 153 at the base. A `map.rs` test: a committed build's wand imports with its spell.
It fails today.

**Acceptance (one command).** `test "$(LEFT E4.13p)" = 0 && echo E4_13p_OK` prints `E4_13p_OK` after the fold;
`difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

**Files** (a lead; `files_you_own.py` closes it): `crates/codex-ingest/src/pcg_import/map.rs`,
`apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`.

**Does not cover:** an item spell of a book we do not hold; charges spent in play.

### E4.13q — Psionic manifesting numbers

Tier `opus`; cargo all; lane `spells`; run C; tokens `classcore`, `diff` (fold). **Depends on:** E4.13h, E4.13k.
New card (D-8). No scout plan.

A psionic class's manifester level, power points and power DC are engine rows the sheet prints, as E4.13h makes
them for casters. The rows came from STC-45 E8.10, closed with rows left.

**Population:** 111 rows, all on the sheet list (`OLD E8.10`): 111 psionic-manifesting-numbers. 1 mechanism.

**RED:** `LEFT E4.13q` prints 111 at the base. A test: a committed psionic build has a power-points row equal to
PCGen's. It fails today.

**Acceptance (one command).** `test "$(LEFT E4.13q)" = 0 && echo E4_13q_OK` prints `E4_13q_OK` after the fold;
`difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

**Files** (a lead; `files_you_own.py` closes it): `src/rules_core/pilot_compute/class_occult_and_psionic.rs`,
`apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`.

**Does not cover:** a psionic class with no committed build; two-word class keys beyond E4.13a's.

### E4.MC — Merge check for Epic 4: gate G-E4, DoD rows 1 to 6

Tier `fable`; cargo all; lane `main`; run C; tokens none. **Depends on:** E4.1, E4.2, E4.3, E4.4, E4.5, E4.6, E4.7,
E4.8, E4.9, E4.10, E4.11, E4.12, E4.13, E5.MC, E6.MC.
Moved from STC-45 E4.MC. No scout plan (`ls $S/artifacts/epic_4/scout | awk 'END{print NR}'` prints 26; none is
for a merge check). The model is STC-45's `artifacts/epic_0/E0.MC_cycle_receipt.md`.
**RED:** `test -s docs/stc/stc-47-pcgen-import/artifacts/epic_4/E4.MC_cycle_receipt.md` fails today: the receipt does not exist.

STC-45's text: "**Acceptance:** G-E4; DoD rows 7 to 12." Changed from STC-45 (D-22): the gate is this package's G-E4
(`acceptance-and-verification.md`) and the rows are this package's DoD rows 1 – 6 (`scope-draft.md §4`), each with
its gate command. STC-45's G-E4 checks change so:
- Differences: the committed count reads 0 **and** both comparison tests pass at one commit, with the oracle
  present. `ruled` rows exist only for the seven `ruled` rulings (D-11). `pf_goldielocks` and `sf_mechanic_drone` are in the set
  (ruling "Make both work"); a dropped file or a `ruled` row for them fails the check.
- Local samples: the 38 local samples (`CODEX_SAMPLE_DIR` set) import, all 38 save, and every error line maps to a
  `complete` card or to a book that STC-48 item 2 owns (STC-45 said "an STC-47 book"; the books went to STC-48,
  `decisions.md §1.3`). The table goes in the receipt; it names no sample file and quotes none (D-13).
- The starter character check: the character keeps its name (`decisions.md §7.1`; D-4 overruled), and the name
  stands in no file outside the D-24 list (G-6).
- The census checks (class lists, class mixes, fields, names and matching) run fresh, never against a stale
  committed census.

The card also removes the `STILL_REFUSED` list itself from E4.4's committed-set import test (E4.13l1 and E4.13l2
each struck one line), and runs the merge check's standing steps: the name gate (D-17,
`git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`);
the STC-46 merge test and rebase (`decisions.md §8.1`); STC-46's `data/` count again (`decisions.md §8.5`); the
verify at the widest build scope (root workspace and `apps/desktop/src-tauri`, with the frontend), every
`test result: FAILED` line attributed to its suite by name; the four-check audit of
`docs/governance/no-stub-mvp-doctrine.md`. It writes no code, data or test.

**Acceptance:** G-E4 holds; the gate commands of DoD rows 1 – 6 pass on `origin/tranche-47`; every E4 card is
`complete` (a `blocked-escalated`, `partial` or `declined` card fails the check); the receipt holds the G-E4 table
with each command and its output, the local-sample table, the audit and a "Does not cover" list.

**Does not cover:** a `.pcg` outside the 62 builds of the committed set and the 38 local samples.
## E5 — monster classes

Lane `monster`, Run B, serial inside: E5.1, E5.2, E5.3, E5.4, E5.MC. E5.1 and E5.4 both write the converter and
regenerate `data/`; E5.2 and E5.3 both write the hub test. One generic mechanism carries the epic (D-3): a monster
race is a race, and its racial hit dice are class levels of a `TYPE:Monster` class. Every card: a failing test first,
the receipt with the four-check audit, an inventory row for a new test file, and a second `opus` agent for the
read-only adversarial review.

Measured at `b7de7a56a5`:
- The hub test holds 7 of 10 tabled casters:
  `awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' apps/desktop/src-tauri/src/pf1_adapter.rs`
  prints 7. The three that wait are Guardian Naga, Spirit Naga and Sorcerer/Cleric (Arcane):
  `grep -c 'waits on the operator' apps/desktop/src-tauri/src/pf1_adapter.rs` prints 1.
- What the oracle gives the four host races (pin `7f818006e3`):
  `awk -F'\t' '$1 ~ /^(Naga \((Guardian|Spirit)\)|Couatl|Dragon \(Gold\))$/' "$PCGEN_REPO_DIR/data/pathfinder/paizo/roleplaying_game/bestiary/b1_races.lst" | tr '\t' '\n' | awk '/^(Naga|Couatl|Dragon|MONSTERCLASS|BONUS:PCLEVEL)/'`
  prints Naga (Guardian) `Aberration:12` and Sorcerer 8; Naga (Spirit) `Aberration:10` and Sorcerer 6; Couatl
  `Couatl Outsider:12` and Sorcerer/Cleric (Arcane) 8; Dragon (Gold) `Dragon:8`.
- The naga race gives no naga class levels. It gives Aberration racial hit dice and casts as a Sorcerer through the
  race. The naga class is a separate monster class that only a naga may take (`PRERACE`).

### E5.1 — A monster race is a race; its racial hit dice are class levels (opus; plan step fable)

**Objective.** A character can take a Pathfinder monster record as its race. The race resolver
(`src/rules_core/race_resolver.rs`) loads `monster/` records as well as `race/` records: size, type, speeds and
ability changes. The converter's `MONSTERCLASS` arm (`crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`,
today Starfinder only) also runs for a Pathfinder monster record. It grants `<n>` levels of the named `TYPE:Monster`
class; `<n>` is read from the record, never typed. The chassis code accepts a monster class when the held race grants
it (`generic_class_chassis.rs`, `multiclass_fold.rs` and `class_catalog_generic.rs`, where `is_conventional` turns it
away today). A monster class is still not a free pick. The race picker offers the monster races that resolve, in one
generic pass, not one per creature. The converter makes the data again (version bump); no record is edited by hand,
and the licence and PI strip stays on. Every test that pins a race, class or record count that the new data moves is
swept: grep the old and the new counts across `tests/`, `src/` and `apps/`.

**Acceptance (one command).**
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop a_monster_race_holds_its_racial_hit_dice_as_class_levels`
passes, and its `N passed` line shows N ≥ 1. The test makes a Naga (Guardian), a Couatl and a Dragon (Gold). Each
saves a change. Each holds the class levels its record's `MONSTERCLASS` states (12 Aberration, 12 Couatl Outsider,
8 Dragon), and its base attack and saves equal that class's chassis row at that level, read from
`data/sheet_rules/bestiary/class/*.json`. The receipt states how many monster races resolve, against E0.1's committed
count of races with racial hit dice. **RED:** the save is refused with `defense.size_modifier.unknown_race` or
`class_chassis.unsupported`.

**Files.** `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`; `data/sheet_rules/**` (made again);
`src/rules_core/race_resolver.rs`; `src/rules_core/pilot_compute/generic_class_chassis.rs`, `multiclass_fold.rs`,
`class_shared_core.rs`; `apps/desktop/src-tauri/src/race_catalog.rs`, `class_catalog_generic.rs`; the race picker
under `apps/desktop/src/characterHub/` (a lead: `raceRoster.ts`); the new test; each test whose pinned count moves.
The list is a lead; the card closes it with `scripts/files_you_own.py` before its first commit. Tokens: `data`, `hub`,
`classcore`. Cargo: all.

**Depends on.** E0.MC and E0.1. Nothing in Epic 4. If E0.P measures this card past one cycle, it splits at the seam
between the converter and the engine; E0.P may narrow the plan, not widen it (`decisions.md §5.10`).

### E5.2 — Guardian Naga and Spirit Naga levels on a naga; the known count policed (opus)

**Objective.** A Naga (Guardian) or a Naga (Spirit) character may add levels of its naga class. Any other race is
refused with the `PRERACE` reason, and the class picker offers the class only to that race. The chassis is the
converted record (`HD:8`, base attack ×3/4, its saves). The known-count rule of STC-45 E2.12 polices the class's
spells from the level its table opens 1st-level spells (12 for Guardian Naga, 10 for Spirit Naga). The race's own
Sorcerer casting stays as the oracle states it. A naga with naga class levels holds its Aberration levels and its
class levels, and casts both ways; the card prints both and never merges them. The hub test's loop gains the two
naga rows, each with its race. A new row keeps its first three fields, so the DoD row 7 awk still counts it. If the
row cannot keep that shape, the card stops and reports; a lane does not edit the gate.

**Acceptance (one command).**
`cd apps/desktop/src-tauri && test "$(awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' src/pf1_adapter.rs)" = 9 && cargo test --locked --bin codex-desktop -- a_spell_past_the_known_count_of_a_tabled_caster a_monster_class_is_refused_to_a_race_its_prerace_does_not_name`
passes, with both tests in the `N passed` line. The second test has a Human take Guardian Naga and is refused.
**RED:** the naga rows fail with `class_chassis.unsupported`; the refusal test finds no `PRERACE` check.

**Files.** `apps/desktop/src-tauri/src/pf1_adapter.rs` (the hub test); the prerace check for a monster class (a lead:
`src/rules_core/pilot_compute/generic_class_chassis.rs`); `apps/desktop/src-tauri/src/class_catalog_generic.rs`. The
list is a lead; `files_you_own.py` closes it. Tokens: `adapter`, `classcore`. Cargo: all.

**Depends on.** E5.1.

### E5.3 — Sorcerer/Cleric (Arcane) from its host race; a host-granted caster prints its spell rows (opus)

**Objective.** A Couatl casts as Sorcerer/Cleric (Arcane) at the caster level its race grants (8), from the Cleric
and Sorcerer lists. `granted_casting_levels` (`src/rules_core/pilot_compute/class_casting_tables.rs`) polices the
known count. `explain_tabled_caster_spell_rows` (same file) reads the granted caster levels as well as the class's own
levels, so the sheet prints the per-day and known rows of a host-granted caster. The hub test's loop reaches 10 rows,
and its doc comment names no class as waiting. One print test per monster class shows its spell rows on the spells
block; each test name holds `tabled_caster`, so DoD row 7's filter runs it. The same function serves STC-45's Psychic
Detective, which reads its levels by the same grant: the receipt lists every print row that moves for it, and the
`print` token covers the golden files.

**Acceptance (one command).**
`cd apps/desktop/src-tauri && test "$(awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' src/pf1_adapter.rs)" = 10 && test "$(grep -c 'waits on the operator' src/pf1_adapter.rs)" = 0 && cargo test --locked --bin codex-desktop tabled_caster`
passes. The `N passed` line includes the hub test and the three print tests (Guardian Naga, Spirit Naga,
Sorcerer/Cleric (Arcane)). **RED:** the Couatl row is refused (no chassis), and no spell row prints for it.

**Files.** `src/rules_core/pilot_compute/class_casting_tables.rs`; `apps/desktop/src-tauri/src/pf1_adapter.rs`;
`apps/desktop/src-tauri/src/print/blocks/spells.rs`; the print tests and any golden file they pin. The list is a lead;
`files_you_own.py` closes it. Tokens: `adapter`, `classcore`, `print`. Cargo: all.

**Depends on.** E5.2 (the same test file).

### E5.4 — The dragon's age kit and racial traits: the race of `pf_goldielocks` (opus; feeds E4.13l1)

**Why the card exists.** D-2, ruled by the operator on 2026-12-06 (Q-2, "Yes, add it", `decisions.md §7.2`). `pf_goldielocks` is a Gold Dragon Great Wyrm with 30 Dragon levels:
`awk -F= '/^(RACE|TOTALLEVELS|CLASS\.1\.(NAME|LEVEL)|SPELLLISTCLASS\.1\.CASTERLEVEL)=/' scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt`
prints race `Dragon (Gold) (Great Wyrm)`, 30 levels, class `Dragon` at 30 and caster level 19. E5.1 gives the race's
8 Dragon levels. The other 22 come from the age kit `Dragon Age 12 ~ Great Wyrm`, one of 12 such kits
(`awk -F'\t' '/^STARTPACK:Dragon Age/{n++} END{print n}' "$PCGEN_REPO_DIR/data/pathfinder/paizo/roleplaying_game/bestiary/b1_kits_race.lst"`
prints 12). The Sorcerer/Cleric (Arcane) caster levels come from the record `Racial Traits ~ Gold Dragon`, which our
data holds only as an unresolved reference (`data/sheet_rules/_defects/unresolved-references.json`). No card of
E5.1 – E5.3 touches either.

**Objective.** The 12 `Dragon Age` kits convert and apply as a creature kit: Dragon levels by age and the age
template. `Racial Traits ~ Gold Dragon` resolves, so its `PCLEVEL` bonus gives Sorcerer/Cleric (Arcane) caster levels
by age. The import maps `Dragon (Gold) (Great Wyrm)` to the race plus the kit (`crates/codex-ingest/src/pcg_import/map.rs`
builds `race_id` today). The caster level is read from the oracle, never typed. The known formula gives
(12 − 3) × 2 = 18 at age 12; the export says 19. The card finds the source of the extra level in the pinned data and
names it in the receipt with the command that shows it. If it finds no source, the card is `blocked-escalated`; it
never types 19. The difference lists, the count and `STILL_REFUSED` stay with E4.13l1.

**Acceptance (one command).**
`scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_monster_race a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level`
passes, with N ≥ 1 in its `N passed` line. The test imports PCGen's sample `pf_goldielocks.pcg` (read through
`$PCGEN_REPO_DIR`). It asserts no refusal, 30 Dragon levels (8 from the race, 22 from the kit, both read from the
data), and a Sorcerer/Cleric (Arcane) caster level equal to the export's `SPELLLISTCLASS.1.CASTERLEVEL`, read from
the export file at test time. If the guest cannot fetch the oracle, the run goes local (`--local`). The test file name
is a lead; the card names it by what it guards and adds its inventory row. **RED:** the import is refused with
`class_chassis.unsupported`, `combat.baseline_unsupported`, `defense.size_modifier.unknown_race`,
`defense.total_save.unsupported` and `skill.selected_modifier.unsupported`, as the import list shows today
(`awk -F'\t' '$1=="pf_goldielocks" && $2=="import"' tests/fixtures/pcg_characters/differences-sheet.tsv`).

**Files.** `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` (the kit and ability arms); `data/sheet_rules/**`
(made again); `crates/codex-ingest/src/pcg_import/map.rs`, `catalog.rs`; the engine reader for a held kit (a lead:
a file under `src/rules_core/pilot_compute/`); the new test. The list is a lead; `files_you_own.py` closes it.
Tokens: `data`, `map`, `classcore`. Cargo: all.

**Depends on.** E5.3. **Ties to E4.13l1:** E4.13l1 depends on E5.4. E5.4 makes the file compute; E4.13l1 then clears
its 381 rows and strikes its `STILL_REFUSED` line. The 381 is the `OWN` command of `scope-draft.md §2` split by build:
`awk -F'\t' 'NR==FNR{c[$1]=$2;next} FNR>1 && c[$5]=="E4.13l"{n[$1]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`
prints 381 `pf_goldielocks` and 60 `sf_mechanic_drone`, 441 in all. The file has 385 rows across both lists; the other
4 are gear-weight rows that E4.13e owns
(`awk -F'\t' '$1=="pf_goldielocks"' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'`
prints 385). E4.13l1 reads its true population from E0.3's file (D-9).

### E5.MC — Merge check for Epic 5 (fable; opus once Fable is retired)

**Objective.** At the epic's merge head on `origin/tranche-47`, re-verify E5.1 – E5.4 and DoD row 7. Run the
widest build scope (`bash scripts/verify.sh`, the full gate) and attribute every `test result: FAILED` line to its
suite by name. Run the four-check audit over the epic's commits and the name scan of D-17. Test whether
`tranche-46` has merged (`git merge-base --is-ancestor origin/tranche-46 origin/develop`) and rebase when it has
(`decisions.md §8.1`). Write the remainder past the three classes into `forward-scope-register.md`, named by
mechanism and sized by E0.1's committed count with its command. Write the retro summary.

**Acceptance (one command).** Gate G7, DoD row 7:
`test "$(awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' apps/desktop/src-tauri/src/pf1_adapter.rs)" = 10 && test "$(grep -c 'waits on the operator' apps/desktop/src-tauri/src/pf1_adapter.rs)" = 0 && python3 scripts/oracle_harness/monster_class_census.py --check && cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop tabled_caster`
passes on the merge head. The receipt also holds the full-gate output with every `FAILED` line attributed, and
`git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`
with 0 hits. **RED (at authoring):** the awk prints 7 and the grep prints 1.

**Files.** `docs/stc/stc-47-pcgen-import/forward-scope-register.md`, `progress.md`, the receipt. Tokens: none.
Cargo: all.

**Depends on.** E5.1, E5.2, E5.3, E5.4, E0.1. E4.MC waits on E5.MC.

## E6 — Starfinder picks

Two lanes, Run B: `sf-sheet` (E6.5, then E6.4b, then E6.MC) and `sf-drone` (E6.4a). E6.4a and E6.5 start at once
after E0.MC. The rule "paper sheet generator; print the rule, do not simulate" binds the epic: no drone total, no
skill-rank budget in code. The census is the one instrument; no card builds a proof harness of its own.

Measured at `b7de7a56a5`, on STC-45's census (`$S/artifacts/epic_6/sf-choice-census.tsv`, where `$S` is
`docs/stc/stc-45-abilities-feedback`):
- Gap rows: 27 of 285 rows hold a verdict outside the five non-gap verdicts:
  `awk -F'\t' 'NR>1 && $9!="ok" && $9!="creation fact" && $9!="granted" && $9!="no record grants it" && $9!="not a class, theme, race or archetype choice"' $S/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}'`
  prints 27.
- The split: `awk -F'\t' 'NR>1 && ($9=="cannot pick"||$9=="cannot change"){n[$10" / "$9" / "$2]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_6/sf-choice-census.tsv`
  prints 10 `E6.5 / cannot pick / skill ranks`, 15 `E6.4 / cannot pick / never offered`, 1 `E6.4 / cannot pick /
  other` and 1 `E6.4 / cannot change / ability increases`. Of the 17 `E6.4` rows, 16 are the drone's:
  `awk -F'\t' 'NR>1 && $10=="E6.4" && $1 ~ /drone/' $S/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}'` prints 16.
- `GAP_CARDS` holds 5 lines:
  `awk '/const GAP_CARDS/{f=1;next} f&&/\];/{exit} f&&/\(/' apps/desktop/src-tauri/src/sf_creation.rs | awk 'END{print NR}'`
  prints 5 (`skill ranks` E6.5; `cannot pick`, `cannot change`, `gate not enforced`, `count not enforced` E6.4).

How each card closes its census line (D-16, `decisions.md §5.6`). The census `card` column keeps `E6.4`. A card makes
its fix and its named tests in its lane. It does not write the census file. Then one `sonnet` agent holds the
`sfcensus` token for the fold: it rebases on `origin/tranche-47`, runs the census test once, writes
`docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv` from the test's `census` lines, strikes the
card's own `GAP_CARDS` line, and pushes. The census producer is the census test run with `--nocapture`, then
`awk -F'\t' '$1=="census"' <log> | cut -f2-`; the first fold confirms the step against STC-45's E6.4 receipt and
writes it in its receipt. A card is `complete` only when its deciding command passes after its fold. STC-45's census
file is never rewritten.

The census test is `#[ignore = "slow"]`; its run time is not measured (E0.P measures it). Cargo for every E6 card is
the desktop workspace, in the lane's own build folder, through `scripts/run_tests.sh` with the guests first.

### E6.5 — Starfinder skill ranks at creation and on the sheet; the per-skill maximum refused in the backend (opus)

**Objective.** The operator's ruling of 2026-12-06 (`decisions.md §1.7`, "Creation + sheet"). Creation asks for the
level-1 ranks. The sheet edits ranks at any time. The backend refuses ranks in a skill above the character level, with
the level-up's existing rule and message (`REFUSED_SKILL_RANKS`, `apps/desktop/src-tauri/src/sf_level_up.rs`). One
path serves both: an optional `skill_ranks` field on `SfChoicesDto` (`None` keeps the saved ranks), carried by
`create_starfinder_character` and `save_starfinder_choices`. No Tauri command is added, so `main.rs` is not touched.
The preview returns the skill rows (id, label, ranks, maximum, class skill or not), the shape `SfLevelUpSkillDto`
already has. The frontend follows the pattern of `SkillAllocationDialog.tsx`, not its code path: a ranks step in
`StarfinderCreateForm.tsx` and a "Skill ranks" dialog on `StarfinderCharacterSheet.tsx`. The rows come from the
backend, and the class's printed `Skill ranks per level` line stands beside them. No point total is computed in Rust
or TypeScript. The census's `pick` reads the ranks saved at creation; its `change` is measured by an edit through the
choices path; the literal `"no"` goes. Ten battleflower archetypes need 2 ranks in Profession (Dancer), so none can be
taken at creation today (`$S/artifacts/epic_6/E6.4_cycle_receipt.md`, attempt 6, "Discovered cards"). A test gives
those ranks at creation and takes one of them. The census line this card strikes at its fold is
`("skill ranks", "E6.5")`.

**Acceptance (one command).**
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop choice_census -- --include-ignored && test "$(awk -F'\t' 'NR>1 && $10=="E6.5" && $9!="ok"' ../../../docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}')" = 0 && cargo test --locked --bin codex-desktop -- starfinder_skill_ranks_above_the_level_are_refused_and_nothing_is_saved a_battleflower_archetype_is_taken_with_dancer_ranks_given_at_creation && cd .. && RUN_DESKTOP_AGENT=e65 node scripts/ui-smoke/run.mjs --only sf-skill-ranks-creation,sf-skill-ranks-sheet`
passes, after the fold has struck `("skill ranks", "E6.5")`. The refusal test asks for 2 ranks in one skill at
creation (level 1) and 3 at level 2 through the sheet edit; each is refused by `REFUSED_SKILL_RANKS`, and nothing is
saved. The two UI smoke rows make a Starfinder character with one rank at creation, then open the sheet dialog and
save one rank. A frontend model test, if the dialog gets one, passes with `cd apps/desktop && npm test -- <its name>`
and has its inventory row. **RED:** the 10 census rows read `cannot pick`; the refusal test finds no rank check on the
choices path; the smoke rows do not exist.

**Files.** `apps/desktop/src-tauri/src/sf_choices.rs`; `apps/desktop/src-tauri/src/sf_creation.rs` (creation saves
ranks; the skill-ranks census row); `apps/desktop/src/boundary/starfinderChoices.ts`, `starfinderCreation.ts`;
`apps/desktop/src/characterHub/StarfinderCreateForm.tsx`, `StarfinderCharacterSheet.tsx`, a new
`StarfinderSkillRanksDialog.tsx` (or an optional `skills` prop on `SkillAllocationDialog.tsx` that leaves the
Pathfinder default unchanged: the smaller diff wins); the two UI smoke rows in
`apps/desktop/scripts/ui-smoke/spec.json` and the rendered `docs/testing/ui-smoke-inventory.md`
(`node apps/desktop/scripts/ui-smoke/render-inventory.mjs`); test-inventory rows for any new test file
(`python3 scripts/test_inventory.py render`, then `check`). The list is a lead; `files_you_own.py` closes it. Token:
`sfcensus` (fold). Cargo: desktop.

**Non-goals.** No Starfinder rank budget in code. No change to `set_skill_allocations` or to the Pathfinder dialog's
behaviour.

**Depends on.** E0.MC.

### E6.4b — An ability increase can be changed after the level-up (sonnet; opus if the replay meets an untested case)

**Objective.** The level-up saves each increase as a record: one `selected_choices` entry per raised score, keyed by
the increase level (for example `sf.ability_increase.5`). Its value names the ability and its step (`str+2`), so an
undo is exact: 18 is 16 + 2 or 17 + 1. No field is added to `ChosenCharacterState`; `SelectedChoice` already holds
`(choice_set_id, selection_id)`. The choices dialog (`SfChoicesDto`, `save_starfinder_choices`) takes a changed
increase. It undoes that level's steps and every later level's, applies the new four, then replays the later levels,
each step by the engine's `sf_abilities::increase_term` (+2, or +1 at 17 or more). The four scores must differ, or the
change is refused by name. A file saved before the record has none: the dialog shows each due increase as "not
recorded", the player states the four once, and stating moves no score (the final scores already hold it). The census
builds a level-5 character through the level-up, changes its increase through the choices path, and sets `change` to
`yes` only if the saved scores move; the literal `"no"` goes. The census line this card strikes at its fold is
`("cannot change", "E6.4")`.

**Acceptance (one command).**
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop choice_census -- --include-ignored && test "$(awk -F'\t' 'NR>1 && $10=="E6.4" && $9=="cannot change"' ../../../docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}')" = 0 && cargo test --locked --bin codex-desktop -- an_ability_increase_changed_at_five_moves_both_scores_by_the_engine_step a_changed_increase_replays_the_later_levels a_file_saved_before_the_increase_record_loads_with_its_scores_unchanged`
passes, after the fold has struck `("cannot change", "E6.4")`. The replay test changes the level-5 increase of a
level-10 character and checks that level 10's step is replayed (+1 at 17). **RED:** the census row
`ability increases` reads `cannot change`; the replay test fails because no record exists.

**Files.** `apps/desktop/src-tauri/src/sf_level_up.rs` (writes the record); `apps/desktop/src-tauri/src/sf_choices.rs`
(the `SfChoicesDto` field, the change and its refusals); `apps/desktop/src-tauri/src/sf_creation.rs` (the
ability-increase census row); `apps/desktop/src/boundary/starfinderChoices.ts`;
`apps/desktop/src/characterHub/StarfinderChoicesDialog.tsx` (the four-score picker); a `*.test.ts` and its inventory
row if the picker gets a model test. The list is a lead; `files_you_own.py` closes it. Token: `sfcensus` (fold).
Cargo: desktop.

**Non-goals.** No use of the Pathfinder ledger (`character_ledger.rs` is Pathfinder-only and bound to its engine).

**Depends on.** E6.5 (the same lane; both write `sf_choices.rs` and `starfinderChoices.ts`, and E6.5's smaller diff to
`SfChoicesDto` lands first).

### E6.4a — The drone's picks are offered, saved and changed (opus; feeds E4.13l2)

**Objective.** A mechanic who takes the drone (the artificial-intelligence pick) is offered every drone pick: the
chassis, the mods, the drone feats and the companion modifier's bonus lines. `sf_creation::discover` walks only the
master's held set today. It gains a second held set for each follower the master holds: the one
`sf_drone_print.rs` already builds (race seed, the master's picks, the master's variables). The follower's `slots`
join the master's; the drone's feat count and automatic picks stay the drone's. Pool member lists become option slots.
Picks save as `selected_choices` keyed by the drone's choosing rule, the key the print already reads. Gates and counts
are the data's, checked in the backend. `discover` has 3 production callers (creation, level-up, the choices dialog),
so one change reaches all three screens: `grep -n "discover(" apps/desktop/src-tauri/src/sf_*.rs` prints 6
lines: the definition (`sf_creation.rs:477`) and 5 calls, 2 of them tests (`sf_creation.rs:1352` and `:1601`). The census builds one mechanic per drone chassis. No
drone total (hit points, EAC, KAC, saves) is computed. The census line this card strikes at its fold is
`("cannot pick", "E6.4")`; the 16 drone rows are all the `cannot pick` rows that name `E6.4`.

**Acceptance (one command).**
`cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop choice_census -- --include-ignored && test "$(awk -F'\t' 'NR>1 && $10=="E6.4" && $9=="cannot pick"' ../../../docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}')" = 0 && cargo test --locked --bin codex-desktop -- a_mechanic_with_the_drone_is_offered_the_chassis_slot a_drone_mod_the_chassis_does_not_allow_blocks_the_save the_drone_block_prints_the_chosen_chassis`
passes, after the fold has struck `("cannot pick", "E6.4")`. **RED:** the census prints 16 drone rows `cannot pick`;
the new test finds no drone slot in `discover`'s output.

**Files.** `apps/desktop/src-tauri/src/sf_creation.rs` (`discover` or a wrapper its 3 callers use; the census
builds); `apps/desktop/src-tauri/src/sf_drone_print.rs` (exposes the held-set builder it already has; no new
compute). `sf_choices.rs` and `sf_level_up.rs` change only if a caller must pass the master's build. Frontend: none
expected; the drone slots render through the existing slot picker. A test-inventory row only if a new test file
appears. Token: `sfcensus` (fold). Cargo: desktop.

**Non-goals.** No drone engine and no drone totals. No import change: `crates/codex-ingest/src/pcg_import/map.rs`
belongs to E4.13l2. No new Tauri command.

**Depends on.** E0.MC. **Ties to E4.13l2:** E4.13l2 depends on E6.4a. E6.4a fixes the save keys of the drone's picks
(the drone's choosing rule ids in the master's `selected_choices`) and makes them offered and checked. E4.13l2 then
maps the companion file `sf_mechanic_drone` onto those keys (D-7: onto its mechanic, not as a character of its own),
clears its 60 rows (the `OWN` split under E5.4 prints 60 `sf_mechanic_drone`) and strikes its `STILL_REFUSED` line.
A census at 0 open rows proves each pick is offered, changeable and gated; it does not prove the drone block prints
PCGen's numbers. That is E4.13l2's comparison.

### E6.MC — Merge check for Epic 6: the census made again, 0 gap rows, `GAP_CARDS` empty (fable; opus once Fable is retired)

**Objective.** At the merge head of the three cards on `origin/tranche-47`, hold `sfcensus` and make the census
again. Strike the last two `GAP_CARDS` lines, `("gate not enforced", "E6.4")` and `("count not enforced", "E6.4")`,
which hold 0 rows today (D-16). An empty `GAP_CARDS` makes any gap that returns fail the census test; today that test
proves only that each gap names a card. Run the widest build scope (`bash scripts/verify.sh`), attribute every
`test result: FAILED` line to its suite by name, run the four-check audit over the epic's commits and the name scan of
D-17, and apply `decisions.md §8.1` (rebase if `tranche-46` has merged). Write the retro summary.

**Acceptance (one command).** Gate G8, DoD row 8:
`test "$(awk -F'\t' 'BEGIN{split("ok|creation fact|granted|not a class, theme, race or archetype choice|no record grants it",a,"|"); for(i in a)S[a[i]]=1} NR>1{if(!($9 in S))n++} END{print n+0}' docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv)" = 0 && test "$(awk '/const GAP_CARDS/{f=1;next} f&&/\];/{exit} f&&/\(/' apps/desktop/src-tauri/src/sf_creation.rs | awk 'END{print NR}')" = 0 && cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop choice_census -- --include-ignored`
passes on a census made at the merge head. The receipt also holds the full-gate output and the name scan with 0 hits.
**RED (at authoring):** on STC-45's copy the first awk prints 27 of 285 rows; the second prints 5.

**Files.** `docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv`;
`apps/desktop/src-tauri/src/sf_creation.rs` (`const GAP_CARDS`); the receipt. Token: `sfcensus`. Cargo: all.

**Depends on.** E6.4a, E6.4b, E6.5. E4.MC waits on E6.MC, and reads it for `sf_mechanic_drone`.

## E7 — closure

Lane `main`, Run D. The procedure is `workflow-instruction.md §11`, and its order is binding: the scan, the
retrospective and the sweep; the release notes; the architecture docs; graphify, last; the pull request, the merge
and the publish watch. One section per card, so the run script finds each. Standing rules
`stc-closure-includes-the-sweep` (the sweep is a card with a gate, run before the pull request, local and remote) and
`graphify-runs-against-final-repo-state` (release notes before graphify; graphify reads the tree that ships; the pull
request is the last act). Lane `main` runs in the lead tree, `.worktrees/tranche-47` on branch `tranche-47` (D-1); no
`stc47-main` tree exists, so the sweep removes every `stc47-` tree and branch.

### E7.1 — The final scan, forward scope, the retrospective and the sweep (fable; gate)

**Objective.** `workflow-instruction.md §11` steps 1 to 3, in that order. If the scan finds anything short, the card
stops there: no retrospective, no sweep, no pull request. It reports what is short with the command that shows it.

1. **The scan.** Every gate of `acceptance-and-verification.md` for DoD rows 1 to 11 holds, each run and its output
   pasted in the receipt. Row 10's first two parts run here: `bash scripts/verify.sh --release` (in the release
   check's own tree; it needs 24 G free, `df -h /`) with every `test result: FAILED` line attributed to its suite by
   name, and the five UI smoke rows this package adds. The board: every row but E7.1 – E7.5 is `complete`
   (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ && $2 !~ /E7\./ && $5 !~ /^ complete *$/' docs/stc/stc-47-pcgen-import/kanban.md | awk 'END{print NR}'`
   prints 0). **A filed blocker does not satisfy the scan**; nor does `partial`, `in-progress`, `todo`,
   `blocked-escalated`, or a `complete` row with part of its criterion deferred. Every deferral the package wrote is
   checked by its stated condition now (`docs/governance/deferral-revisit-doctrine.md`).
2. **Forward scope**, part of the scan, because a deferral with no home is a carve-out. (a) File in
   `../stc-48-intake.md` the item `scope-draft.md §5` promises: the monster classes, kit classes and monster races past
   the ones this package made, with E0.1's committed count and its command (`grep -n -i 'monster' docs/stc/stc-48-intake.md`
   finds no such item at authoring). (b) Not this card: the close date for STC-46's deferral L-2
   (`../stc-46-rule-packs/forward-scope-register.md §3`: "after L-1, or when STC-47 closes, whichever is later") is
   recorded by the lead at `workflow-instruction.md §11` step 9 (`forward-scope-register.md` F-4), because E7.2 –
   E7.5, the merge and the publish watch run after this card. (c) Record the 0.48 target of the strings C1 wrote, and that at
   0.48 the same decision recurs if the testers have not upgraded (`../stc-48-intake.md` items 1 and 3). (d) Carry
   the 121 first-party books STC-48 item 2 owns as an open item and list STC-48 as not opened. (e) Keep the Pack B
   choice-gap item open in `forward-scope-register.md` until its receipt is confirmed (`../stc-47-intake.md` item 7).
   (f) File corrections 1 and 2 of `decisions.md §10` into `../stc-47-intake.md`; no other card edits it.
3. **The retrospective.** `python3 scripts/retro.py summary --since <launch date> --json`, then write
   `docs/retro/pcgen-import-retrospective.md`: the raw tally, what the data says, what worked, what did not, changes
   for the next package, what it does not cover. **Cite it from `references/README.md` in the same commit.**
4. **The sweep**, local and remote. Remove every `.worktrees/stc47-*` worktree and every `stc47/*` branch, local and
   on `origin`; their build folders `$HOME/cargo-target/stc47-<lane>` (not `stc47-handoff`, `stc47-locks` or `stc47-main`: E7.2 –
   E7.5 still use them, and the lead removes them at `workflow-instruction.md §11` step 9); the `.worktrees/stc-47-intake` worktree and the
   `stc-47-intake` branch, local and on `origin`, once `git merge-base --is-ancestor origin/stc-47-intake origin/tranche-47`
   exits 0; the scratchpad page images and `dist/`. A remote branch merged into `tranche-47` is deleted without
   asking. **Never** touch `develop`, `main`, `test`, `update-index`, `tranche-47`, a `locked` tree, another
   package's trees and branches (STC-46's lanes, `tranche-46`, `stc-46-intake`, `stc45-main`, `tranche-45`), or the
   release check's tree and build folder (`.worktrees/release-check`, `$HOME/cargo-target/release-check`). The
   receipt holds the found and the removed counts, each with its command. At authoring origin holds 7 heads
   (`git ls-remote --heads origin | awk 'END{print NR}'`), one of them `stc-47-intake`. Inside this card the branch
   and tree removals may go to a `haiku` agent; the found and removed counts are this card's.

**Acceptance (one command).**
`test "$(git ls-remote --heads origin | awk '{sub("refs/heads/","",$2); print $2}' | awk '$0 ~ /^stc47\// || $0=="stc-47-intake"' | awk 'END{print NR}')" = 0 && test "$(git worktree list | awk '/stc47-|stc-47-intake/' | awk 'END{print NR}')" = 0 && test "$(git branch --list 'stc47/*' 'stc-47-intake' | awk 'END{print NR}')" = 0 && test -s docs/retro/pcgen-import-retrospective.md && grep -q pcgen-import-retrospective docs/stc/stc-47-pcgen-import/references/README.md && echo E7_1_OK`
prints `E7_1_OK`, and the receipt holds the scan's output, the forward-scope entries and the sweep's counts. The
first five clauses are DoD row 12's gate without its graphify clause, which E7.4 closes. **RED (at authoring):** the
remote check prints 1 and the worktree check prints 1 (`stc-47-intake`); the retrospective does not exist.

**Files.** `docs/retro/pcgen-import-retrospective.md`; `docs/stc/stc-47-pcgen-import/references/README.md`,
`forward-scope-register.md`, `receipts.md`, `progress.md`; `docs/stc/stc-48-intake.md`; `docs/stc/stc-47-intake.md`.
Tokens: none. Cargo: all (`verify.sh --release`, local only). Delete any build folder the card made when it ends.

**Depends on.** E0.MC, E4.MC, E5.MC, E6.MC, and through them every other card of the board. **Does not cover:** the
publish and the pull request (E7.5); the graph (E7.4).

### E7.2 — Release notes, final; the pointer resolves to them (sonnet)

**Objective.** `workflow-instruction.md §11` step 4. The final `release-notes.md` replaces the interim notes C1
wrote. The seven H2 sections stay, in canonical order, none empty. Every figure carries its command. User-visible:
the import prints PCGen's numbers (difference count 0); the "Import Errors" section and the report prompt;
languages, biography and notes land in their own fields; the new starter character (under its own name, `decisions.md §7.1`); the
three monster classes playable and printed; the Starfinder picks (the drone, the ability increase, skill ranks at
creation and on the sheet). Operational: the retirement notes now say 0.48; no wire value is removed; installed apps
still upgrade. Known issues: what the package does not cover, copied from the receipts' "Does not cover" with each
population and denominator. No rule text from a book, no sample content, no trait name from a local sample. After any
rebase on `develop`, the card checks the pointer again (D-19): `docs/stc/current-release.json` names this package's
notes, and 0.47 never goes back to 0.46.

**Acceptance (one command).**
`test "$(grep -c 'STC-47 INTERIM NOTES' docs/stc/stc-47-pcgen-import/release-notes.md)" = 0 && test "$(python3 tools/release/resolve_release_notes.py --repo-root .)" = docs/stc/stc-47-pcgen-import/release-notes.md && python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-47-pcgen-import/release-notes.md && echo E7_2_OK`
prints `E7_2_OK`. The validator's success line is not read at authoring; the card's first run quotes it in the
receipt. The final notes hold neither the word `placeholder` nor `STC-47 INTERIM NOTES`.
**RED:** `! grep -q 'placeholder\|STC-47 INTERIM NOTES' docs/stc/stc-47-pcgen-import/release-notes.md`. The notes are not final: the file still holds the placeholder status (before C1) or C1's interim sentinel (after C1).

**Files.** `docs/stc/stc-47-pcgen-import/release-notes.md`; `docs/stc/current-release.json` (only if a rebase moved
it). Tokens: none. Cargo: none.

**Depends on.** E7.1. A scan that is short stops the chain before this card.

### E7.3 — Architecture docs, with a claims critic over every added line (opus)

**Objective.** `workflow-instruction.md §11` step 5. Run the architecture truth-up
(`BUNDLE_DIR=docs/stc/stc-47-pcgen-import bash scripts/architecture-truth-up.sh`, which drives
`scripts/architecture_truth_up.py` with `--integration-target develop --receipts-md docs/stc/stc-47-pcgen-import/receipts.md --bundle STC-47`).
Bring the pages this package changed up to the code: the import (Import Errors, the report, notes and biography,
the drone companion file), the rules engine (monster races and their racial hit dice, host-granted casters, the age
kit, the seven `ruled` rulings' rows), and persistence (the one-skill-per-specialty save shape, the ability-increase record, the
Starfinder skill ranks). Then a second `opus` agent, read-only, checks every added line against the code it names.
A claim it cannot find in the code is removed or fixed. The pages STC-46's E7.3 also touches keep both packages' text
(`decisions.md §8.2`).

**Acceptance (one command).**
`awk '/truth-up/ && /STC-47/{t=1} /claims critic/ && /STC-47/{c=1} END{exit !(t && c)}' docs/stc/stc-47-pcgen-import/receipts.md && echo E7_3_OK`
prints `E7_3_OK`: the truth-up receipt and the critic's receipt are both in `receipts.md §3`, and the critic's
receipt lists 0 open claims. **RED:** `receipts.md` holds neither receipt.

**Files.** `docs/architecture/pcg-import.md`, `rules-engine.md`, `persistence.md` (the list is a lead; the truth-up
tool names the pages); `docs/stc/stc-47-pcgen-import/receipts.md`. Tokens: none. Cargo: none.

**Depends on.** E7.2.

### E7.4 — Graphify, last, on a clean tree equal to `origin/tranche-47` (sonnet)

**Objective.** `workflow-instruction.md §11` step 6. Graphify reads the tree that ships. Precondition: the
unfiltered `git status --porcelain` prints nothing, and `git rev-parse HEAD` equals
`git rev-parse origin/tranche-47`. Dirty or behind means settle first. **Never `--force`, never `graphify update`.**
If the node-count guard exits 1, the card files the receipt and goes on (operator ruling of 2026-11-17: the graph
stays as it is until a time when no package runs); the receipt says which commit graphify saw and the exit code. The receipt commit
comes after the run, so the commit named is the one graphify read.

**Acceptance (one command).**
`grep -q -E 'graphify ran at [0-9a-f]{10}' docs/stc/stc-47-pcgen-import/artifacts/epic_7/E7.4_cycle_receipt.md && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/tranche-47)" && test -z "$(git status --porcelain)" && echo E7_4_OK`
prints `E7_4_OK` after the receipt is pushed. With E7.1's clauses this closes DoD row 12. **RED:** the receipt does
not exist.

**Files.** `docs/stc/stc-47-pcgen-import/artifacts/epic_7/E7.4_cycle_receipt.md`; `receipts.md` (one line in §3).
Tokens: none. Cargo: none.

**Depends on.** E7.3.

### E7.5 — The pull request, the merge, and the publish watch on three systems (fable; gate)

**Objective.** `workflow-instruction.md §11` steps 7 and 8. Re-run E7.1's scan with the exemption narrowed to E7.5,
and DoD row 13's first clause with `&& $2 !~ /E7\.5/` added (`acceptance-and-verification.md` G-13). Commit E7.5's
row as `in-progress`; the lead's commit at `workflow-instruction.md §11` step 9 marks it `complete`. Open the pull request:
`gh pr create --base develop --head tranche-47`. Wait inside the turn on `gh pr checks <n> --watch`, under
`scripts/wait_for.py` with a limit (it refuses a missing target and stops at the limit). When every check is green,
`linux-build-check` among them (DoD row 10, third part), the lead merges `tranche-47` into `develop`
(`gh pr merge <n> --merge`) on the standing authority of 2026-11-20. Then it watches the `develop` run of
`publish-tester-release.yml` to green on all three systems, with `scripts/wait_for.py --run <id> --limit <seconds>`
after a check that the run id exists. A red check or a red publish is a blocker, not a closure. `develop → test` and
`test → main` stay the operator's. If STC-47 merges before STC-46, the lead sends the STC-46 lead session the request
of `decisions.md §8.4` and D-19, so STC-46's E7.2 does not set the pointer back.

**Acceptance (one command).**
`test "$(gh pr view tranche-47 --json state -q .state)" = MERGED && gh pr checks tranche-47 | awk -F'\t' '$1 ~ /linux-build-check/{n++; if($2!="pass")bad++} END{exit !(n>0 && !bad)}' && m=$(gh pr view tranche-47 --json mergeCommit -q .mergeCommit.oid) && test "$(gh run list --workflow publish-tester-release.yml --commit "$m" --json conclusion -q '.[0].conclusion')" = success && echo E7_5_OK`
prints `E7_5_OK`. E7.5 commits nothing after the merge: it returns the merge commit and the publish run id with its
three jobs green, and the lead writes both in `progress.md` (`workflow-instruction.md §11` step 9). **RED:** no
pull request exists.

**Files.** `docs/stc/stc-47-pcgen-import/artifacts/epic_7/E7.5_cycle_receipt.md`; `progress.md`. Token: `gate` (one
holder at a time, the run's own token; STC-46's E7.5 holds its own). Cargo: none.

**Depends on.** E7.4.

### E7.6 — The merged develop goes into the tranche-48 and tranche-49 trees (sonnet)

**Objective.** Operator ruling 2026-12-11 (`decisions.md §7.12`): "After we get a successful merge ... along with a
successful build - i want to push that code to the tranche-48 and tranche-49 worktrees so that they start
up-to-date." Runs only after E7.5 returns the merge commit and a green publish run. `git fetch origin`. Then, for
each of `.worktrees/tranche-48` and `.worktrees/tranche-49`: check `git -C <tree> status --porcelain`. If it prints
nothing, `git -C <tree> merge --no-edit origin/develop`. If the branch has a copy on `origin`, push it (no force).
If the tree is not clean, do NOT merge, do not stash and do not commit another session's files: report the tree to
the lead, who asks the operator or that package's lead session. A merge conflict is the same: `git merge --abort`,
then report. The card runs no build and no test in those trees; their own packages do.

**Acceptance (one command).**
`m=$(gh pr view tranche-47 --json mergeCommit -q .mergeCommit.oid) && git merge-base --is-ancestor "$m" tranche-48 && git merge-base --is-ancestor "$m" tranche-49 && echo E7_6_OK`
prints `E7_6_OK`. **RED:** before the merge of E7.5 the command fails. Like E7.5, the card commits nothing on
`tranche-47`; the lead's last commit (`workflow-instruction.md §11` step 9) marks E7.5 and E7.6 `complete` together.

**Does not cover:** whether tranche-48 or tranche-49 build or pass their tests after the merge.

**Files.** The branches `tranche-48` and `tranche-49` (merge commits only). Tokens: none. Cargo: none.

**Depends on.** E7.5.
