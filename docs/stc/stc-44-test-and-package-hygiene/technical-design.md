---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
artifact_type: technical-design
date: 2026-11-30
status: planning — paths marked *new* are design choices the owning card confirms in its receipt
---

# STC-44 Technical Design

STC-44 ships no product feature. Its design is four small instruments and three large mechanical changes. The
instruments come first, because each large change is accepted by an instrument and not by a reading of the diff.

## 1. The instruments

| Instrument | Path (*new*) | Job | Built by | Used by |
|---|---|---|---|---|
| Timing | `scripts/test_timing.py` | Run a named suite; write build, link and run time, slowest tests, and tests run / skipped / ignored to JSON | E0.1 | every E1 card, E1.MC, E3.4, E3.MC, E5.1 |
| Test census and inventory | `scripts/test_inventory.py` (`census`, `check`) | List every test unit; fail when a unit is not in the inventory or a row's file is gone | E0.2, E3.6 | E3.1, E3.MC, `scripts/verify.sh`, CI |
| Package-name guard | `scripts/package_name_guard.py` | Count package names and paths in code outside comments and in names, by class; later fail on any rise | E0.3, E4.1 | E4.2 – E4.MC, `scripts/verify.sh`, CI |
| Docs link check | `scripts/check_doc_links.py` | Every relative link in `docs/**/*.md` resolves | E4.4 | E4.MC, `scripts/verify.sh` |

Rules for all four (`AGENTS.md` rules 7 and 8):

- Each has a selftest that is a `scripts/verify.sh` stage, with a fixture that makes it fail.
- Each prints what it does **not** cover. The guard's known hard part is telling a comment from code in each
  language (`.rs`, `.ts`, `.tsx`, `.py`, `.sh`, `.mjs`, `.yml`, `.json`, `.toml`); E0.3 proves it per language with a
  fixture and a hand check of 60 lines.
- Python, standard library only. No new dependency.

## 2. Speed changes (Epic 1)

The order is fixed so that each change is measured against the one before it.

| Step | Change | Where | What it can and cannot do |
|---|---|---|---|
| E1.1 | `sccache` as the compiler wrapper | the dispatch prefix, `scripts/verify.sh`, a cache folder outside `/tmp` | Reuses compiles across worktrees and empty build folders. Does not speed up linking or test run time |
| E1.2 | `mold` linker | `.cargo/config.toml` (Linux targets), Linux CI jobs | Cuts link time. Linux only; macOS and Windows unchanged |
| E1.3 | One permanent verify tree and build folder | `scripts/verify.sh`; `AGENTS.md` (the exception, D-8) | The release check starts warm. Guarded against a foreign source tree |
| E1.4 | `cargo-nextest`, on trial | `scripts/verify.sh`, `pr-tests.yml` | Per-test timing, shards, retries. Does not run doc tests: a `cargo test --doc` step stays |
| E1.5 | Shards, resume, re-run failures only | the release-check path of `scripts/verify.sh` | A 3-hour single process becomes restartable pieces |
| E1.6 | PR check as two parallel jobs; docs-only skip | `.github/workflows/pr-tests.yml` | Wall time is the longer job, not the sum. One always-run job reports the result so a required check never hangs |
| E3.4 | Root test files grouped into a few programs | `tests/` | Fewer link steps: 292 programs today (`ls tests/*.rs \| awk 'END{print NR}'`). Tests that share global state may need a lock or their own program; the card finds them by running the grouped program |

**Not changed:** `jobs = 6` (`decisions.md §4`), the 3-cargo-process limit, the Proxmox host, and what any kept
test checks.

**The unknown.** The cause of the local/CI gap is not known at authoring (`scope-draft.md §2`). If E0.1 shows the
cause is something this table does not address, E0.4 adds the card that addresses it and the operator sees it at
E0.G. If E0.1 shows CI is fast because it skips tests, that list goes to the operator at E0.G as a finding; making
CI run them is in scope only if it needs no new infrastructure.

## 3. Test verdicts, renames and the inventory (Epic 3)

Data flow, one file per step, each the next step's input:

```
E0.2 test-census.tsv  →  E3.1 verdicts.tsv  →  E3.2 delete-list.md  →  E3.G operator reply
        →  E3.3 (delete, merge, slow)  →  E3.4 rename-map.tsv (applied by script)
        →  E3.6 docs/testing/test-inventory.tsv → test-inventory.md  →  the check in verify.sh and CI
```

- **The conservation check.** E3.3 and E3.4 change which tests exist and what they are called. Neither may lose a
  kept test by accident. Each card proves: tests run before − deleted − merged away − moved to `slow` = tests run
  after, using the timing instrument's tests-run count.
- **The `slow` tier.** One tier, one name, one command. It is not in the default run and not in the PR check. The
  release check runs it. DEFAULT; the inventory names every test in it.
- **Names.** A test file, module or function is named for what it checks. It never carries an SD, epic, card,
  tranche or agent (operator, 2026-11-30; standing memory 2026-11-29 and 2026-11-30).

## 4. Package names and the folder move (Epic 4)

- **Guard classes:** file or folder name · test or function name · other identifier · string literal or data ·
  package-path read. Comments, `*.md` and `docs/` are never counted. The one allowed path read is the release
  pointer (`decisions.md §8`): `docs/release/current-release.json` until E4.4, `docs/stc/current-release.json`
  after it.
- **Order:** ratchet (E4.1) → remove path reads (E4.2) → rename (E4.3) → move folders and the pointer (E4.4) →
  rule source (E4.5). The path reads go before the move so that no test breaks only because a folder moved: the
  operator's rule is *"If something is going to break, i want to know it, i want to fix it"*, and a test that
  reads a package file is the thing to fix.
- **Names users already hold.** A saved character file, a wire name or an update-contract field that contains a
  package name is not renamed by a card. It is listed and escalated (E4.3). Canonical schemas are the wire
  contract (standing memory).
- **Folder map:** `docs/release/S[D]-NN-<slug>` → `docs/stc/stc-NN-<slug>`, 34 rows, written to
  `artifacts/epic_4/folder-map.tsv` and applied by script with `git mv` so history follows.

## 5. What this design does not cover

- Whether a kept test is a *good* test. Verdicts remove tests with no job; they do not improve the others.
- macOS and Windows build time.
- UI-smoke run time (E1.5's shard rule applies to it; no card re-designs the suite).
- The cause of the local/CI gap, until E0.1.
