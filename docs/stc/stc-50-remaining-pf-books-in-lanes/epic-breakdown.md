---
title: STC-50 — epic breakdown
artifact_type: epic-breakdown
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — epic breakdown

## 1. Parallel/serial map (read this first)

| Card | Parallel? | Tier | Notes |
|---|---|---|---|
| P0 Pilot, 2 lanes (CODEX-203) | yes-always | sonnet | starts at go; old tools, uncommitted table row (D-8); writes only D-5 paths |
| B1 Lane tool (CODEX-204) | yes-always | opus | first track B card; the wide run waits for it |
| B4 PR workflows (CODEX-207) | yes-always | opus | touches only `.github/workflows/*.yml` and one test |
| B5 Quick-stage list (CODEX-208) | yes-always | opus | measures stages; writes `workflow-instruction.md §6` and its receipt |
| B2 Generated registration lists (CODEX-205) | yes-after-B1 | opus | uses B1's `book.json` shape; the only card that edits the registration files |
| B3 Count command (CODEX-206) | yes-after-B2 | opus | pins and aggregate files; reads B2's generated lists |
| Book lanes, 127 (youtrack.md §3) | yes-after-B1 and P0 | sonnet | one agent, one branch, one folder per book; file-disjoint by D-5; in flight at once: D-9 |
| J1 Batch join 1 (CODEX-209) | no: after B2, B3, B4, B5 and batch 1's lanes | opus | PR = `tranche-50` into `develop` (D-4) |
| J2–J13 (CODEX-210…221) | no: J(n) after J(n-1) merged and its lanes | opus | may prepare on top of J(n-1)'s branch while J(n-1)'s check runs; opens its PR after the merge |
| Z1 Closure (CODEX-222) | no: after the last started batch | opus | operator removes unstarted batches after 2026-12-25 (D-1 item 5) |

Track A (lanes) and track B run side by side: lanes write only `data/corpus/<id>/` and two per-lane files (D-5); track
B writes code, scripts and workflows and never a book folder. Track C (joins) is serial. **Cross-package:** none live
(STC-48 and STC-49 are merged; STC-51 is not started). Book order and batches: `content-unit-inventory.md §2`.

## 2. Track B cards (code, test first)

**B1 — Lane tool (CODEX-204).** RED first: a test that runs the tool on one unheld book in a scratch tree and fails
when anything outside D-5's paths changes. Build:
- `scripts/book_lane.py` (B1 creates it) `run --id <id> --pcgen-path <path>`: runs the one-book steps and writes `data/corpus/<id>/`
  only. The Python tools take the book in memory (`FileFinder(book_dirs=...)`, `scripts/supersession_register_gate.py`),
  so `book_inventory_producer.py` and `book_census.py` run for an unheld book with output in the lane's folder.
- A one-book mode (`--book <id> --pcgen-path <path> --out data/corpus/<id> --repo <root>`) for the per-kind corpus
  generators that write `data/corpus/<book>/<kind>/`: `ingest_spells`, `ingest_race_traits`, `gen_cache_feat_gap`,
  `gen_cache_equipment_gap`, `gen_cache_class_feature` (with `--coordinates`), `gen_settled_corpus`; plus the enrichers
  that write the book's records. One binary, `book_lane_data`, holds them. The repo root is an argument, never a path
  baked at compile time (a known trap: `cd` into another tree rendered the wrong package).
- `scripts/book_lane.py needs <path>` prints the books a book needs; a test makes it agree with `required_campaigns`
  (`crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs`) on every held book.
- `scripts/book_lane.py check --id <id>`: the lane check (§3 L5). The `book.json` schema lives here.
- A test that the corpus loaders and `corpus-bundle` accept a `book.json` at the book root.
- Built once: `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-lane-tool cargo build --locked --release -p codex-ingest --bin book_lane_data`,
  copied to `$HOME/cargo-target/stc50-lane-tool/bin/` and made read-only (`chmod a-w`). Lanes call that copy.
- Not in B1, by design: `sheet_rule_convert`, the gap-table and settle generators, `gen_class_feature_grants`,
  `rules_tables_package`. They write shared files; the join runs them (J step 4).
- Done: tests green through the door; `python3 scripts/affected_tests.py --base origin/tranche-50` output in the receipt.

**B2 — Registration lists generated from manifests (CODEX-205).** RED first: a test that the generated lists equal the
committed ones, and a test that adding one `book.json` adds the book everywhere. Build a generator
(`--write` / `--check`) that reads every `data/corpus/*/book.json` and writes the hand-edited lists the scout counted
(about 23; B2 lists them by `git grep` and writes the list in its receipt): `BOOK_DIRS`, the `RuleSetId` variant,
`pub mod` lines, catalog chain lists, generator `BOOKS` tables. Give all 51 held folders a `book.json` (the 7 without
`LICENSE.json` get one, per `docs/governance/ogl-pi-blacklist.md`; `beastiary` has no table row and B2 says why).
Proof of one code path: on the held books alone, `--check` reproduces today's lists byte for byte. A stage in
`scripts/verify.sh` runs `--check`.

**B3 — One count command (CODEX-206).** RED first: a test that a changed record count makes `--check` fail. One command
(`--write` / `--check`) derives the pinned counts and the aggregate generated files (`data/sheet_rules/_*` and the
other aggregates) from the tree. The scout's sizes for both are estimates from one STC-48 book (intake, scout facts);
B3 lists the real files by `git grep` of each count and writes the list in its receipt. On `develop` as it is, `--write` changes nothing.

**B4 — PR workflows (CODEX-207).** RED first: a test over `.github/workflows/*.yml` that fails while the root job's
`cargo test --locked --workspace` lacks `--no-fail-fast`, or while a workflow with a `pull_request` trigger lacks
`concurrency: ... cancel-in-progress: true`. Today 7 such workflows lack it
(`cd .github/workflows; for f in *.yml; do grep -q pull_request $f && ! grep -q cancel-in-progress $f && echo $f; done | wc -l`).

**B5 — Quick-stage list for a batch join (CODEX-208).** Measure the wall time of each candidate stage
(`bash scripts/verify.sh --local --only <stage>`) on `develop`: the `QUICK_STAGES` of `scripts/verify.sh` that no
workflow runs, plus `corpus-sweep`, `sheet-rules-check`, `token-coverage`, `pi-sweep`, `declared-pi-audit`,
`corpus-bundle`, `supersession-gate`. Write the fixed list with each time into `workflow-instruction.md §6`. Never
`--quick` (STC-48 retro §6 item 2: 32,921 s), never a full local verify.

## 3. Book lane criterion (L1–L6), used by every book card

`<id>` and `<path>` are the row of `content-unit-inventory.md §2`. Commands: `workflow-instruction.md §4`.

- **L1. Data.** `book_lane.py run` wrote `data/corpus/<id>/` for every kind the book has. Product Identity is sorted by
  the tools (`docs/governance/ogl-pi-blacklist.md`); no file is edited by hand for it.
- **L2. License.** `data/corpus/<id>/LICENSE.json` holds the OGL/PI split.
- **L3. Manifest.** `book.json`: id, PCGen path, license split, kinds with PCGen and held counts, the books it needs
  (`book_lane.py needs`), its todo entries.
- **L4. Accounted.** Per kind, held plus excluded equals the PCGen count, each excluded unit named by reason.
- **L5. Check.** `book_lane.py check --id <id>` exits 0, and the scope check prints nothing (`workflow-instruction.md §4`).
- **L6. Receipt and card.** Receipt at `artifacts/lanes/<id>.md` (D-11); card `Done`; a gap over the time box is a todo
  entry in `book.json` and the receipt, not a fault (D-2).

## 4. Batch join steps (J1–J13)

`workflow-instruction.md §5` has the commands. In order: branch; take each finished lane's folder; B2 `--write`; the
whole-tree generators and the converter once; B3 `--write`; the §6 stages; one sampled book; ONE push; one PR check;
fix once; drop a book that still fails (it becomes a todo entry) rather than merge red; merge; alpha green; copy the
batch's todo entries into `todo.md` with cards.

## 5. Z1 — Closure (CODEX-222)

Board read-back (every card `Done`, or a todo card in `todo.md`, or removed by the operator's word); `todo.md`
complete; retrospective `docs/retro/<slug>-retrospective.md` with its YouTrack section, cited in `references/README.md`;
`docs/architecture/corpus-ingest.md` "How to onboard a book" rewritten for the lane path; `release-notes.md`; sweep of
local and remote `stc50/*` branches and the lane tool folder; graph: no (D-13).
