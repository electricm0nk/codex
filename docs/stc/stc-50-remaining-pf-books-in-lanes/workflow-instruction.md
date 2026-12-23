---
title: STC-50 — workflow instruction
artifact_type: workflow-instruction
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — workflow instruction

The lead orchestrates; every card runs inside a dispatched agent call (one turn each; commit and push before the turn
ends). Map: `epic-breakdown.md §1`. Cards: `youtrack.md`.

## 1. The go command (operator says "go")

1. Preflight (§2).
2. Dispatch at once, in parallel: P0 (sonnet), B1, B4, B5 (opus).
3. When B1 is `Done`: B2, then B3 (opus).
4. When B1 and P0 are `Done`: set the time box and lanes-in-flight from the P0 receipt (D-9; write the values in
   `progress.md`), build the shared lane tool once (§4.1), then dispatch book lanes in table order, up to that number at once.
5. When J1's gates hold (`epic-breakdown.md §1`): J1, then each J(n) in turn. After Friday 2026-12-25 ask the operator
   which unstarted batches leave the scope.

## 2. Preflight (lead, at go and at every resume)

`git -C .worktrees/stc50-package status --porcelain` is empty; `git worktree list`; `df -h $HOME` shows 24 G or more
free; `bash scripts/fetch-pcgen-oracle.sh` exits 0 (sets `PCGEN_REPO_DIR` and `PCGEN_CORPUS_ROOT`, checks the pin);
the YouTrack search `subtask of: CODEX-201` count matches `youtrack.md §3`.

## 3. Dispatch prefix (every agent prompt starts with this)

```text
STC-50, card <key> (<YouTrack id>). Package: docs/stc/stc-50-remaining-pf-books-in-lanes/. Read AGENTS.md, then
the card's section of epic-breakdown.md, then decisions.md D-2, D-5, D-9.
- Own tree and branch: git worktree add .worktrees/stc50-<key> -b stc50/<key-or-book/id> origin/tranche-50
  (a batch join after J1: origin/develop). Before your first write: git status --porcelain is empty.
- Write scope: <lane: data/corpus/<id>/, artifacts/lanes/<id>.md, docs/retro/events/stc50-lane-<id>.jsonl;
  track B and joins: the files the card names>. Nothing else. Stage named paths only: never git add -A or git add .
- Never git stash. Never --force push. PCGen only through $PCGEN_REPO_DIR / $PCGEN_CORPUS_ROOT, never a literal path.
- License: Product Identity sorted per docs/governance/ogl-pi-blacklist.md, by the tools. No publisher art, no cover
  image, no logo. No brand name in a file name.
- Tests only through scripts/run_tests.sh. Start with python3 scripts/affected_tests.py --base origin/tranche-50.
  No full suite, no slow tier, no wide verify.sh, no verify.sh --quick: the door refuses a wide run with exit 77,
  and that is the rule, not a fault to work around.
- Time box <value from progress.md>. A problem that does not yield inside it is a todo entry (decisions.md D-2):
  what, where, the command that shows it. Then move on.
- Cargo (track B, joins only): CARGO_TARGET_DIR=$HOME/cargo-target/stc50-<key>, one per tree; at most 3 cargo
  lanes on the host; delete it when the card ends. Lanes run no cargo (section 4.1).
- RETRO_ACTOR=stc50-<key-or-lane-id>; log corrections, incidents, todo entries with scripts/retro.py.
- YouTrack: card In Progress at start, Done when the check passes, comment the commit and receipt path. Never print
  the key. A question for the operator: comment it (3 options max, plus your pick), tag needs-todd, stop that card.
- Receipt (short, decisions.md D-11): what was converted, each count with its command, check result, todo entries,
  card id, commit. No second checker; the batch join samples one book.
- Commit message ends with the Co-Authored-By and Claude-Session lines the lead gives you. Push, then report.
```

Every `Agent`/`agent()` call sets `model` (D-10): lanes and P0 `sonnet`; B1–B5, J1–J13, Z1 `opus`.

## 4. A lane (book card)

`scripts/book_lane.py` and `book_lane_data` are made by B1; the names are B1's contract.

```bash
# in .worktrees/stc50-lane-<id>, branch stc50/book/<id>
eval "$(bash scripts/fetch-pcgen-oracle.sh --quiet)"            # exports PCGEN_CORPUS_ROOT, PCGEN_REPO_DIR
export PATH=$HOME/cargo-target/stc50-lane-tool/bin:$PATH        # the shared lane tool book_lane_data (4.1)
python3 scripts/book_lane.py needs "<path>"                      # the books it needs
python3 scripts/book_lane.py run --id <id> --pcgen-path "<path>" # writes data/corpus/<id>/ only
python3 scripts/book_lane.py check --id <id>                     # the lane check: exit 0
python3 -c "import json;[print(t['what'],'|',t['where'],'|',t['command']) for t in json.load(open('data/corpus/<id>/book.json'))['todo']]"
                                                                 # the todo entries: copy them into the receipt
git diff --name-only origin/tranche-50...HEAD; git status --porcelain   # scope check: only the D-5 paths
git add data/corpus/<id> docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/lanes/<id>.md docs/retro/events/stc50-lane-<id>.jsonl
```

The scope check fails a lane if any path outside D-5 is listed. A tool that rewrote another file: restore it with
`git checkout -- <file>` and log a retro `incident`. The lane check (B1 defines it) covers: `book.json` schema; per kind
held plus excluded equals PCGen; every record has a `license` field; the PI-blacklist fields carry the marker; the
books it needs are held or are lanes; all JSON parses. It runs in seconds to minutes and reads no shared file.

### 4.1 The shared lane tool

B1 builds `book_lane_data` once into `$HOME/cargo-target/stc50-lane-tool/` and copies it to `bin/`, read-only. The
lead rebuilds it only when B1's code changes, never per lane. What `run` makes in the lane (B1 receipt,
`artifacts/track-b/B1.md`): the units of the book in memory; the records of `template`, `power`, `domain`, `language`,
`skill`, `deity`, `ability` and `race_trait` (the Python ingests); `data.member_types` and the `_settled/` bundles
(`book_lane_data`); `LICENSE.json` (kept if it exists, counts updated) and `book.json`. Every other kind (equipment,
equipment modifier, feat, spell, class feature, monster, monster ability, race, class, ...) is made at the join by the
whole-tree generators: `run` names each such unit `join: ...` in `book.json` and writes one todo entry per kind. This is
the fallback below, kind by kind; the lane does not write those entries itself, it copies them to its receipt.
A `run` without `book_lane_data` on `PATH` still works and adds one todo entry for it. **Fallback** if B1's Rust part is not `Done` when the
pilot is: lanes run the Python steps only (inventory, census, needs, license, manifest), and the per-kind records of
that batch are made at its join with the whole-tree generators; each such lane writes one todo entry per kind left.

### 4.2 P0, the pilot

As §4, but on today's tools (D-8): add the row to `BOOK_DIRS` in the lane's tree and never commit it; run the
generators of `docs/stc/stc-48-paizo-books-first-ten/technical-design.md §3` that write `data/corpus/<id>/`; commit
only the D-5 paths. Measure per book: wall time (`/usr/bin/time -v`: elapsed and maximum resident size), cargo build
time, and the tokens the agent call reports. Write them in the P0 receipt.

## 5. A batch join (J card)

```bash
# .worktrees/stc50-J<n>, branch stc50/batch-<n> from origin/tranche-50 (J1) or origin/develop (J2 on)
for id in <the batch's ids whose card is Done>; do git checkout origin/stc50/book/$id -- data/corpus/$id; done
<B2 generator> --write                       # registration lists from every book.json
# the whole-tree generators and the converter, once, in the order of
# docs/stc/stc-48-paizo-books-first-ten/technical-design.md §3, then the enrichers and rules_tables_package --write
cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --write
<B3 count command> --write
bash scripts/verify.sh --local --only <each stage of section 6>
```

Then: sample one book (`echo <ids> | tr ' ' '\n' | shuf -n1 --random-source=<(yes <n>)`): run its lane check again in
the join tree and compare 5 of its records with PCGen by hand; write it in the receipt. ONE push; open the PR into
`develop` (J1: `tranche-50`); watch the check. Fix leftovers in one round, one push. A book that still fails leaves the
batch (`git rm -r data/corpus/<id>`, regenerate), and is a todo entry. Never merge red. The lead merges with
`scripts/merge_pr.sh <n>` and watches `publish-tester-release.yml` to green. Copy the batch's todo entries into
`todo.md`, one card each (`youtrack.md §4`).

## 6. The fixed quick-stage list (B5 writes it)

Not written yet. B5 replaces this line with the stages, each with its measured time and the command. Until then no
join starts.

## 7. Where each run goes

| Run | Where |
|---|---|
| Lane check | local, the lane's tree, seconds to minutes |
| Track B unit tests | local through `scripts/run_tests.sh` (the door) |
| Batch join stages (§6) | local, the join's tree |
| Wide check | GitHub, `pr-tests.yml`, once per batch |

The test broker owns the two test machines (no direct ssh; client `lab_lease.py` in repo
`electricm0nk/trantor.test-broker`, token file `~/.config/codex/test-broker.token`, login user `tester`, image `codex`
with a warm build and the PCGen data). The door cannot lease yet (todo T-1); nothing in this package waits for it.

## 8. Lead's reconcile (after each wave and at resume)

Read the cards against `youtrack.md`; append to `progress.md` (only the lead writes it); move found todo entries to
`todo.md`; cancel superseded GitHub runs.
