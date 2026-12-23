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
for id in <the batch's ids>; do sed -i 's|"classified_by_cycle": "STC-50 lane (scripts/book_lane.py run)"|"classified_by_cycle": "book lane (scripts/book_lane.py run)"|' data/corpus/$id/LICENSE.json; done
                                             # lane branches made before fix round 1 of J1 carry the package name in
                                             # LICENSE.json (the only package-name line on all 127 of them); lanes are not re-run
for id in <the batch's ids>; do python3 scripts/book_lane.py check --id $id 2>&1 | grep -q '^FAIL zero records' \
  && { echo "LEFT OUT $id: zero records on disk and none to make"; rm -rf data/corpus/$id; }; done
                                             # a book with nothing to make (blood_of_the_ancients: only a .pcc) leaves
                                             # before the generators; the corpus license test refuses an empty book
python3 scripts/book_registry.py --join <the batch's ids>   # each new book.json gets the rows it needs and can derive
                                             # (oracle env set); prints one `todo` line per row a person writes
                                             # into that book.json `registry` (artifacts/track-b/B2.md, "by hand")
python3 scripts/book_registry.py --write     # registration lists from every book.json
# the whole-tree generators, release build, in this order (cargo run --locked --release -p codex-ingest --bin <name>):
#   gen_settled_corpus, gen_cache_equipment_gap, gen_equipment_gap_tables, gen_feat_gap_tables,
#   gen_cache_class_feature --coordinates (CLASS_FEATURE_INVENTORY_JSON = the added inventory),
python3 scripts/book_registry.py --join <the batch's ids> && python3 scripts/book_registry.py --write
                                             # again: the gap tables the generators wrote admit the books to the
                                             # gap lists; rebuild, then
#   gen_cache_equipment_gap, gen_cache_feat_gap (they read the compiled gap tables; a run that finds every
#   record on disk still exits 1 "zero records written": not a failure), enrich_equipment_raw_tokens (never
#   with ENRICH_FORCE_MOD_REFRESH: a whole-corpus forced sweep rewrites held records enriched before the
#   .COPY= base fold), enrich_class_raw_tokens, gen_class_feature_grants,
#   gen_settled_corpus AFTER the enrichers (the settled file reads the enriched raw tokens; before them
#   `gen_settled_corpus --check` stays drifted), rules_tables_package --write and --check
for id in <the batch's ids>; do python3 scripts/book_lane.py run --id $id --pcgen-path <path>   # keeps registry and
  python3 scripts/book_lane.py check --id $id --after-join; done   # unchanged records; an empty book fails here:
                                             # it leaves the batch (git rm -r data/corpus/<id>, --write, inventory)
cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --write
python3 scripts/book_counts.py --write      # B3: the added inventory, token coverage and record_vars generators,
                                             # then the 13 count pins from data/rules_tables rows; prints each moved
                                             # pin with its derive command, and the "by hand" pins (engine-computed:
                                             # run each named test, its failure prints the new value). The new ids
                                             # must already be in the added inventory before the converter:
                                             # python3 scripts/book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json --book <ids>
python3 scripts/book_counts.py --check      # exit 0 (artifacts/track-b/B3.md)
python3 scripts/book_registry.py --check     # exit 0 (also the verify.sh stage book-registry)
bash scripts/verify.sh --local --only <each stage of section 6>
```

Then: sample one book (`echo <ids> | tr ' ' '\n' | shuf -n1 --random-source=<(yes <n>)`): run its lane check again in
the join tree and compare 5 of its records with PCGen by hand; write it in the receipt. ONE push; open the PR into
`develop` (J1: `tranche-50`); watch the check. Fix leftovers in one round, one push. A book that still fails leaves the
batch (`git rm -r data/corpus/<id>`, regenerate), and is a todo entry. Never merge red. The lead merges with
`scripts/merge_pr.sh <n>` and watches `publish-tester-release.yml` to green. Copy the batch's todo entries into
`todo.md`, one card each (`youtrack.md §4`).

## 6. The fixed quick-stage list (B5 writes it)

Measured by B5 (CODEX-208) on 2026-12-23, tree `stc50/B5` at `580809bad0` (origin/tranche-50), one stage at a time,
each with `timeout 900 bash scripts/verify.sh --local --only <stage>`, `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-B5`
(a warm build folder, 1.6 G, from a stopped earlier run: the two cargo stages in the list will be slower from a cold folder),
while one other card built on the host. Seconds are wall time of that command (`date +%s.%N` before and after). The raw
table is in `artifacts/track-b/B5.md`.

**How the candidates were picked.** `QUICK_STAGES` of `scripts/verify.sh` (line 158) less what a workflow runs
(`grep -n -E 'cargo test|slow_tier|npm test|npm run typecheck|verify\.sh' .github/workflows/*.yml`, and the two
`python3` steps of `pr-tests.yml` lines 65 and 69), plus `corpus-sweep`, `sheet-rules-check`, `supersession-gate`
(`token-coverage`, `pi-sweep`, `declared-pi-audit`, `corpus-bundle` are already in `QUICK_STAGES`).

**Left to GitHub (not in the list):** `root-lib` (`pr-tests.yml` `cargo test --locked --workspace`), `frontend-install`,
`frontend-typecheck`, `frontend-test` (`pr-tests.yml` `npm ci`, `npm run typecheck`, `npm test`).

**Added by J1 fix round 1:** `test-inventory` and `package-name-guard`. They are the two steps of the PR job
"Classify changed files" (`pr-tests.yml` lines 65 and 69); when either fails, GitHub skips every test job. J1 ran
only the guard's selftest, and its PR check failed on the guard (`string_or_data: 0 -> 214`). Both take seconds.

**Too slow for a join: left to GitHub or a todo entry (not in the list, not run again):**
- `class-dump`: hit the 900 s timeout (exit 124) in `cargo run --locked --bin v06_class_state_dump`; no process of it
  was left after the timeout. No workflow runs it.
- `class-census`: not run, by the card (it can take hours). No workflow runs it.

**The list: 36 stages, all passed, sum 1,643.2 s** (B5's 36; J1 fix round 1 added 2 (22.6 s and 3.9 s, timed alone on the J1 tree), now 38) (`awk -F'\t' '$3==0{s+=$2;n++} END{print n, s}'` over the B5
timing table). Three stages build with cargo (`corpus-sweep`, `sheet-rules-check`, and the dropped `class-dump`):
count them as one cargo lane. **No stage wrote a tracked file** (`git status --porcelain` empty after each one). What
writes is `verify.sh` itself: every run appends one `verification` event to `docs/retro/events/<RETRO_ACTOR, lower case>.jsonl`
(B5 set `RETRO_EVENTS_DIR` to a scratch folder); in a join tree, commit or restore that file
(`git checkout -- <path>`, or delete it when the run made it new).

One command for the whole list (stages run in the order given):

```bash
CARGO_TARGET_DIR=$HOME/cargo-target/stc50-J<n> bash scripts/verify.sh --local --only preflight-disk --only preflight-oracle --only oracle-pin-selftest --only producer-selftest --only doneness-selftest --only package-name-guard-selftest --only package-name-guard --only test-inventory --only name-terms --only slow-list-check --only doc-links-selftest --only doc-links --only pi-redaction-selftest --only provenance-selftest --only reachability-audit-selftest --only reachability-audit --only groundtruth-guard-selftest --only supersession-gate-selftest --only shape-coverage-standing-gate-selftest --only shape-coverage-standing-gate --only cycle-scope-gate-selftest --only missing-engine-tables --only tauri-resources-tracked --only pcgen-residue-gate --only crate-wall --only token-coverage-selftest --only token-coverage --only audit-selftest --only reclaim-selftest --only driver-selftest --only corpus-sweep-selftest --only corpus-trap-audit-selftest --only pi-sweep --only declared-pi-audit --only corpus-bundle --only supersession-gate --only sheet-rules-check --only corpus-sweep
```

| stage | seconds | command | writes tracked files |
|---|---:|---|---|
| `preflight-disk` | 0.3 | `timeout 900 bash scripts/verify.sh --local --only preflight-disk` | no |
| `preflight-oracle` | 0.4 | `timeout 900 bash scripts/verify.sh --local --only preflight-oracle` | no |
| `oracle-pin-selftest` | 2.1 | `timeout 900 bash scripts/verify.sh --local --only oracle-pin-selftest` | no |
| `producer-selftest` | 19.3 | `timeout 900 bash scripts/verify.sh --local --only producer-selftest` | no |
| `doneness-selftest` | 0.5 | `timeout 900 bash scripts/verify.sh --local --only doneness-selftest` | no |
| `package-name-guard-selftest` | 2.6 | `timeout 900 bash scripts/verify.sh --local --only package-name-guard-selftest` | no |
| `package-name-guard` | 22.6 | `timeout 900 bash scripts/verify.sh --local --only package-name-guard` | no |
| `test-inventory` | 3.9 | `timeout 900 bash scripts/verify.sh --local --only test-inventory` | no |
| `name-terms` | 2.6 | `timeout 900 bash scripts/verify.sh --local --only name-terms` | no |
| `slow-list-check` | 22.8 | `timeout 900 bash scripts/verify.sh --local --only slow-list-check` | no |
| `doc-links-selftest` | 1.0 | `timeout 900 bash scripts/verify.sh --local --only doc-links-selftest` | no |
| `doc-links` | 6.1 | `timeout 900 bash scripts/verify.sh --local --only doc-links` | no |
| `pi-redaction-selftest` | 0.4 | `timeout 900 bash scripts/verify.sh --local --only pi-redaction-selftest` | no |
| `provenance-selftest` | 0.3 | `timeout 900 bash scripts/verify.sh --local --only provenance-selftest` | no |
| `reachability-audit-selftest` | 4.2 | `timeout 900 bash scripts/verify.sh --local --only reachability-audit-selftest` | no |
| `reachability-audit` | 1.9 | `timeout 900 bash scripts/verify.sh --local --only reachability-audit` | no |
| `groundtruth-guard-selftest` | 0.5 | `timeout 900 bash scripts/verify.sh --local --only groundtruth-guard-selftest` | no |
| `supersession-gate-selftest` | 0.5 | `timeout 900 bash scripts/verify.sh --local --only supersession-gate-selftest` | no |
| `shape-coverage-standing-gate-selftest` | 0.8 | `timeout 900 bash scripts/verify.sh --local --only shape-coverage-standing-gate-selftest` | no |
| `shape-coverage-standing-gate` | 35.5 | `timeout 900 bash scripts/verify.sh --local --only shape-coverage-standing-gate` | no |
| `cycle-scope-gate-selftest` | 1.4 | `timeout 900 bash scripts/verify.sh --local --only cycle-scope-gate-selftest` | no |
| `missing-engine-tables` | 1.5 | `timeout 900 bash scripts/verify.sh --local --only missing-engine-tables` | no |
| `tauri-resources-tracked` | 4.2 | `timeout 900 bash scripts/verify.sh --local --only tauri-resources-tracked` | no |
| `pcgen-residue-gate` | 103.7 | `timeout 900 bash scripts/verify.sh --local --only pcgen-residue-gate` | no |
| `crate-wall` | 89.1 | `timeout 900 bash scripts/verify.sh --local --only crate-wall` | no |
| `token-coverage-selftest` | 0.6 | `timeout 900 bash scripts/verify.sh --local --only token-coverage-selftest` | no |
| `token-coverage` | 9.9 | `timeout 900 bash scripts/verify.sh --local --only token-coverage` | no |
| `audit-selftest` | 2.9 | `timeout 900 bash scripts/verify.sh --local --only audit-selftest` | no |
| `reclaim-selftest` | 28.3 | `timeout 900 bash scripts/verify.sh --local --only reclaim-selftest` | no |
| `driver-selftest` | 1.5 | `timeout 900 bash scripts/verify.sh --local --only driver-selftest` | no |
| `corpus-sweep-selftest` | 18.6 | `timeout 900 bash scripts/verify.sh --local --only corpus-sweep-selftest` | no |
| `corpus-trap-audit-selftest` | 1.6 | `timeout 900 bash scripts/verify.sh --local --only corpus-trap-audit-selftest` | no |
| `pi-sweep` | 5.9 | `timeout 900 bash scripts/verify.sh --local --only pi-sweep` | no |
| `declared-pi-audit` | 241.7 | `timeout 900 bash scripts/verify.sh --local --only declared-pi-audit` | no |
| `corpus-bundle` | 97.6 | `timeout 900 bash scripts/verify.sh --local --only corpus-bundle` | no |
| `supersession-gate` | 0.5 | `timeout 900 bash scripts/verify.sh --local --only supersession-gate` | no |
| `sheet-rules-check` | 666.7 | `timeout 900 bash scripts/verify.sh --local --only sheet-rules-check` | no |
| `corpus-sweep` | 265.7 | `timeout 900 bash scripts/verify.sh --local --only corpus-sweep` | no |

`sheet-rules-check` (666.7 s) is most of the sum: it runs a debug `cargo run -p codex-ingest --bin sheet_rule_convert -- --check`.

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
