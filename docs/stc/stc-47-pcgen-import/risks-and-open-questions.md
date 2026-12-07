---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: risks-and-open-questions
date: 2026-12-06
status: authored, not launched
---

# STC-47 Risks and Open Questions

Every command runs from the repo root on `tranche-47` at `b7de7a56a5`. `S` is `docs/stc/stc-45-abilities-feedback`.
Card IDs, lanes and tokens are those of `kanban.md` and `decisions.md §5`. A figure marked *scout* comes from a scout
plan or a card digest and was not run again here.

## §1 Risks, ranked

| # | Risk | Effect | Control |
|---|---|---|---|
| 1 | **Size.** One package owns the whole difference table: 10,735 rows (`cat tests/fixtures/pcg_characters/difference-count.txt`) across 23 E4.13 cards, the parent included. STC-45's own projection said its Run C passes 7 days at 57 discovered E4.13 cards (`grep -n 'run C passes 7 days' $S/artifacts/epic_1/e1.mc/projection.txt`). One desktop comparison run took 1,467 s and 1,678 s at STC-45 (`grep 'finished in' $S/artifacts/epic_1/e1.7/gates.txt`), and every fold runs it | Run C passes the 7-day line; the folds queue on the `diff` token | E0.P prices each E4.13 card by its rows from E0.3's owner map, not as one cycle; no run passes 7 days without a re-plan; the fold is one `sonnet` holder (`decisions.md §5.6`); a card takes its population from E0.3, never from the moved text (D-9) |
| 2 | **Stale scout plans.** 26 of 28 moved cards have a plan, made on `tranche-45` (`ls $S/artifacts/epic_4/scout \| awk 'END{print NR}'`). The folder's last commit is `a8a191fe0c` (2026-12-05); 66 commits and 238 changed paths lie between it and HEAD, 23 of them under `src`, `apps`, `crates` or `data` (`c=$(git log -1 --format=%h -- $S/artifacts/epic_4/scout); git rev-list --count $c..HEAD; git diff --name-only $c HEAD \| awk 'END{print NR}'; git diff --name-only $c HEAD -- src apps crates data \| awk 'END{print NR}'`). Known drift: E4.13f 862 rows against 686 in the text, E4.13a 659 (656), E4.13g 489 (488), E4.13n 107 (112) (`OWN` of `scope-draft.md §2`); E4.10's plan predates `BookRegistry` | a card fixes a line that moved, or closes against a stale population | the plans are leads, not evidence; each card starts with a read-only refresh of its `path:line` anchors at the lane's base; populations come from E0.3 (D-9); a ruling beats a plan (D-15); E4.13o, E4.13p and E4.13q have no plan and start with a scout step (`decisions.md §4`, item 3) |
| 3 | **A 0 over a narrow comparison.** The count is 0 only for what the comparison reads. A read that newly works adds rows (E4.13b: about 197, *scout*). With the oracle absent, every sample SKIPs and the gate passes in silence (E4.13l and E4.13n digests) | DoD row 1 reads green and proves nothing (`AGENTS.md` rule 7) | E0.4 widens the comparison first and may raise the count (D-10); DoD row 1's gate starts with `verify.sh --local --only preflight-oracle`; the count only goes down after E0.3; each receipt states what its proof does not cover; E4.13 re-derives the end state by command, never by a sum of the children |
| 4 | **The STC-46 fence.** STC-46 makes a write by another package to its file-touch sets, outside its shared list, a stop (`../stc-46-rule-packs/risks-and-open-questions.md §3`). Its list does not name `print/**` or `ui-smoke/spec.json` (`git show origin/tranche-46:docs/stc/stc-46-rule-packs/epic-breakdown.md \| grep -c -E 'print/\*\*\|spec\.json'` prints 0). Up to 13 of 26 STC-47 plans name a print block and 4 of 26 name `spec.json` (`grep -lE 'print/blocks/(core\|spells\|gear\|notes)\.rs' $S/artifacts/epic_4/scout/*.md \| awk 'END{print NR}'`; the same with `ui-smoke/spec\.json`) | STC-46 halts its own run when STC-47 lands a print change | C0 does not pass until STC-46's list names both or the operator rules (`decisions.md §8.4`); §5 below is the full split |
| 5 | **STC-47 changes Pathfinder print on purpose; STC-46 holds a print baseline.** STC-46's E0.3 recorded the print golden tests at its base and its E6.MC holds to them; its R-13 says Pathfinder prints "as before" (review finding `crossbundle-04`) | if STC-47 merges first, STC-46's E6.MC sees a print change it did not make and escalates | named in the §8.4 request to the STC-46 lead: the package that merges second re-takes its print baseline after the rebase. **Not yet agreed**; it is R-3 in §2 |
| 6 | **The baked data path.** The memory note `sheet-rule-package-path-is-baked-at-compile-time` holds in part. The live loader now reads `CODEX_REPO_ROOT`, else the compile-time checkout (`sed -n 366,369p src/rules_core/corpus_loader.rs`). But 20 files still join `data/sheet_rules` to their own root (`git grep -l 'join("data/sheet_rules")' -- src apps crates \| awk 'END{print NR}'`), some from `env!("CARGO_MANIFEST_DIR")` (`src/rules_core/ability_budget.rs:1741`, `src/rules_core/ability_prereqs.rs:142`); the macro appears 127 times in 85 files (`git grep -c 'env!("CARGO_MANIFEST_DIR")' -- src apps/desktop/src-tauri/src crates \| awk -F: '{s+=$2; f++} END{print s, f}'`) | a before/after compare run from another tree reads a mix of two trees' data and reports a false "0 changes" (E4.11, E5.1, E5.4, every `data` card, the fold) | a compare runs only in the tree that built the binary; a swap of `data/sheet_rules` is made at the baked path and restored (`git status --short` empty after), or through a symlink-farm root with its own build folder; never `cd` into another worktree to render; `verify.sh` refuses a build folder last used by another tree |
| 7 | **The box stops under load.** 3 cargo processes is the box-wide limit, shared with STC-46 (D-20). 50 of 58 cards build (39 of them both workspaces) across 17 lanes (`python3 -c "import json;d=json.load(open('spine.json'));print(sum(c['cargo']!='none' for c in d['cards']),sum(c['cargo']=='all' for c in d['cards']),len(d['lanes']))"` in the package folder). More fan-out than that stopped the VM twice (guest OOM, 2026-08-30; rust-lld soft-lockup with 4 lanes, 2026-09-02) and once with one lane and no sign (2026-09-06) (memory `proxmox-host-stops-vm-on-guest-oom`) | many lane trees hold uncommitted work when the VM dies | the door's limit of 3 (`scripts/run_tests.sh`, wait 60 s up to 2,400 s, then exit 75); `jobs = 6` (`awk '/^jobs/' .cargo/config.toml`), never overridden; guests first; one turn ends in a commit and a push; after a stop, lanes are recovered one at a time, never in `parallel()` |
| 8 | **`data/` writes.** E4.1, E4.7, E4.11, E4.13d, E4.13j, E4.13m, E4.13n2, E4.13n4, E5.1 and E5.4 hold `data` | a regenerated `data/sheet_rules` drops the licence and PI stripping and moves pinned counts (E4.11 and E5 digests) | one `data` holder at a time, in `token_priority` order; never `sheet_rule_convert --write`, never `classify.py`, never a corpus regeneration; a count change gets a sweep of old and new counts |
| 9 | **The name rules.** E4.12's starter character keeps a third-party name: the operator ruled "Keep the name" on 2026-12-06 (`decisions.md §7.1`; D-4 overruled). `scripts/name_term_guard.py` scans only STC-46's five folders and does not know this name | the name spreads past that one starter character, or another third-party name enters with it | the name gate of D-24 (G-6, first three clauses): the files that hold the name, less the allowed list, print 0 (the exact command is G-6's first clause in `acceptance-and-verification.md`; it prints 0 today: all 6 files that hold it, 180 lines, are under `tests/fixtures/pcg_characters/`, which the list allows); the seed must hold the name; the guard runs over the whole diff at G-6 and at every merge check (D-17) and refuses every guarded name |
| 10 | **Rows that waited on a ruling.** Q-5 (a) holds 106 rows of E4.13h, (b) 22 rows of E4.13k, (c) 2 rows of E4.13d (*scout*) | had no ruling come, E4.13, E4.MC and DoD row 13 could not close | ruled 2026-12-06 (`decisions.md §7.5` – `§7.8`): (a), (b) and (d) are fixes; (c) is 2 `ruled` rows of `§2.11`. No row waits now |
| 11 | **The monster race list.** E5.1 makes every race with racial hit dice a race; the picker may then offer about 1,187 monster races (*scout*, E5 digest) | a race list too long to use | the lead's answer is written on E5.1 as a lead default (D-14); a UI smoke row for the picker |
| 12 | **The tier contract.** An `agent()` with no `model` runs on the lead's model; Haiku returned a running verify as `green:false` with an empty failure list twice (memory `haiku-cannot-hold-a-long-run-return-contract`) | quota spent on the wrong tier; a false red costs a fix round | `awk '/agent\(/ && !/model:/' docs/stc/stc-47-pcgen-import/artifacts/cycle_0/workflow.js` prints nothing before launch; Haiku never waits on a run or verifies; the script reads `green:false` with no failures as "not finished" |
| 13 | **Disk.** Each lane folder grows to about 15 G root plus 2.5 G desktop per full sweep (memory `full-sweep-on-shared-checkout`); STC-46's lanes share the disk. Today 1.2 T free (`df -h / \| tail -1`) | `Bus error` from `ld`, a run that looks like a compiler bug | `df -h /` shows 24 G or more before a build and between dispatches; each lane deletes its build folder at the end |

## §2 Open questions

The five rule and scope questions, Q-1 to Q-5, are **answered** (operator, 2026-12-06, from a pick-list;
`decisions.md §7`, `progress.md ## Operator replies`). None is open. The table keeps each question with its options,
the lead's default and the operator's pick.

| # | Context | Options | Lead default | Operator's pick (2026-12-06) |
|---|---|---|---|---|
| Q-1 | E4.12's starter character carries a third-party name under the exception of 2026-12-03. The brand-name rule of 2026-12-05 is later, and the name guard does not know this name | (a) name it by function in code, data, tests and docs; (b) keep the name under the 2026-12-03 exception, written in `docs/governance/ogl-pi-blacklist.md` | (a) (D-4) | "Keep the name": (b). D-4 overruled; the name gate is D-24 |
| Q-2 | `pf_goldielocks` needs the Dragon racial class at 30 levels (8 racial, 22 from the age kit) and the Gold Dragon race. Without them its 381 rows stay and DoD row 2 cannot hold | (a) in STC-47, as the race's own levels (E5.4); (b) out, and the file leaves the set with a `ruled` row (the operator refused this in `decisions.md §1.6`) | (a) (D-2) | "Yes, add it": (a) |
| Q-3 | `sf_mechanic_drone` is a drone companion file. Codex prints a drone on its mechanic's sheet today, and SD-42 refused the file by design | (a) the file imports onto its mechanic; with no mechanic, the drone is listed under "Import Errors"; (b) the drone imports as a character of its own (a new kind of character) | (a) (D-7) | "Onto its mechanic": (a) |
| Q-4 | E4.13c adds a Dodge part to the printed Armor Class box: 8 parts, not 7. That changes the printed sheet of every Pathfinder character and every seed render hash | (a) print it, as PCGen exports it; (b) keep 7 parts and fold Dodge into an existing part | (a) | "Yes, print it": (a) |
| Q-5a | A chosen spell's own caster level, DC, times and unit: 106 rows of E4.13h (*scout*). PCGen and the printed rule differ on a held spell | (a) an engine row per held spell that prints the rule; (b) PCGen's figure | (a) | "Engine row per spell": (a) |
| Q-5b | Multiclass base saves: 22 rows of E4.13k (*scout*). PCGen's figure against Codex's recorded rule in `docs/architecture/rules-engine.md` | (a) PCGen's way; (b) Codex's way, as a `ruled` row | (a) | "PCGen's way": (a) |
| Q-5c | A fighter's speed in heavy armour: 2 rows of E4.13d (*scout*). PCGen prints 20 ft; the rulebook says 30 ft | (a) Codex's way, as a `ruled` row; (b) PCGen's way, a fix | (a), needing a yes | "Codex's way, 30 ft": (a). The 2 rows are `ruled` rows of `decisions.md §2.11` |
| Q-5d | The Cloak of the Manta Ray's natural armour: E4.13j. Codex adds it to the Armor Class today; PCGen does not | (a) PCGen's way: it prints as its conditional line and is not added; (b) Codex's way, as a `ruled` row | (a); E4.13j's receipt says it reverses the test that called the old reading correct | "PCGen's way": (a) |

**Before launch, outside the five.** These are not rule questions. Each blocks C0.

| # | Context | Options | Default |
|---|---|---|---|
| R-1 | The operator instructed on 2026-12-06 that the package be built. That is not the go to launch (`scope-draft.md §7`) | (a) go, accepting `decisions.md §3` (with the rulings of `§7`, already given); (b) go, naming the defaults to change; (c) no go | none: **no go = no launch** |
| R-2 | STC-46's shared list does not name `print/**` or `ui-smoke/spec.json` (§1 risk 4) | (a) the STC-46 lead adds both; (b) the operator rules | the lead asks the STC-46 lead session first (`decisions.md §8.4`) |
| R-3 | STC-47's Pathfinder print changes trip STC-46's print baseline after the first merge (§1 risk 5) | (a) the package that merges second re-takes its own print baseline; (b) STC-46 re-takes it after any STC-47 merge | **(a)**, put in the same request as R-2 |

## §3 Not self-healable (a card returns `blocked-escalated`)

The card stops, names the exact ruling, write scope or precondition it needs, and waits. A filed blocker is not
`complete` (DoD row 13).

- No go is recorded (R-1), or STC-46's shared list is not amended and the operator has not ruled (R-2).
- A guarded name, book content or a sample's name or text is found in a commit on `tranche-47` (it needs a history
  decision).
- A card needs to write a file that STC-47 never writes (§5, set 3) or that STC-46 owns (§5, set 2).
- STC-46 writes a file in an STC-47 token outside the shared list of §5, set 1.
- The Chance Savior record's licence or PI status is unclear (D-5).
- A trait E0.2 finds missing comes from a book we do not hold (D-6): it goes to the intake for its own ruling.
- A scout question falls in one of D-14's two classes and is not Q-4 or Q-5 (both ruled): a change to what the printed sheet shows on
  every Pathfinder character, or a place where the printed rule and PCGen disagree.
- A `ruled` row would be needed for a ruling outside the seven `ruled` rulings of `decisions.md §2` (D-11).
- A drone or monster case needs a new kind of character (Q-2 and Q-3 were answered (a), so this is a new case).
- The full verify is red at the base (E0.MC) in a way that is not this package's.

## §4 Self-healable (the card or the lead fixes it and goes on)

| Event | Fix |
|---|---|
| A scout `path:line` moved | the card's read-only refresh finds it again at the lane's base |
| RED does not reproduce on the pre-change tree | the card returns `declined` with the output; the lead re-plans the card |
| A read that newly works adds rows | the fold gives each row a mechanism and an owner card; `check_difference_table.py … --board docs/stc/stc-47-pcgen-import/kanban.md` ends in `OK` |
| A rebase conflict in an appended file (test inventory, slow tier, smoke spec, `generate_handler!`) | keep both rows; make the rendered twin again |
| A rebase conflict in code at the fold | `declined` back to the card's own tier |
| A push loses a race | fetch, rebase, push; retry 5 times, then `blocked-escalated` (`CLAIM-EXISTS`) |
| Cargo slots are full, or both guests are busy or down | the door waits up to 2,400 s or runs local; exit 75 means "nothing was run" and the script dispatches again |
| `preflight-oracle` fails | `scripts/fetch-pcgen-oracle.sh` to the pin in `scripts/pcgen-oracle-pin.env` |
| Disk below 24 G | the lead deletes finished lanes' build folders, never the release check's |
| The VM stops | `git log` and `git status` in every lane tree; recover lanes one at a time; restart the gate that died |
| A wait agent returns `green:false` with no failures | the script reads "not finished" and dispatches the wait again on `sonnet` |
| A pinned count moves | a sweep of the old and new counts over tests, `src` and `apps` |
| STC-46 merges into `develop` first | the next merge check rebases `tranche-47` by the rules of §5, set 1 |
| E0.P finds the plan too wide | it narrows the plan; a wider plan needs the lead's review recorded in `decisions.md §5` |

## §5 The file-touch partition with STC-46

The fence, measured: `origin/tranche-46` is now `e3b1a6243a` (`git rev-parse --short origin/tranche-46`), with 198
changed paths against `develop`, 0 under `data/` and 0 under `src/`, `apps/desktop/src-tauri/src/` or
`crates/codex-ingest` (`git diff --name-only origin/develop...origin/tranche-46 | awk '/^data\//{d++} /^(src\/|apps\/desktop\/src-tauri\/src\/|crates\/codex-ingest)/{n++} END{print d+0, n+0, NR}'`).
`scope-draft.md §6` measured 185 at `dcaff8e28b`; the branch moves, so C0 and every merge check run it again.

**Set 1, shared.** Both packages write. The second package to merge into `develop` rebases; a generated file is made
again, never merged by hand (`decisions.md §8.2` has the rule for each).

| File | STC-47 writes |
|---|---|
| `apps/desktop/src-tauri/src/main.rs` (`generate_handler!`) | one command (E4.5) |
| `docs/testing/test-inventory.tsv`, `docs/testing/test-inventory.md` | rows; then `render` and `check` |
| `scripts/slow-tier.tsv` | rows |
| `apps/desktop/scripts/ui-smoke/spec.json`, `docs/testing/ui-smoke-inventory.md` | rows (E4.2, E4.5, E4.12, E6.5) |
| `apps/desktop/src-tauri/src/print/**` | the Pathfinder blocks (`print` token); STC-46 adds one pack layout entry |
| `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/Cargo.lock`, `Cargo.lock` | the version line (C1) |
| `docs/stc/current-release.json` | its notes (C1, E7.2); the package that merges last sets it; 0.47 never goes back (D-19) |
| `scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**` | under its own `gate` token (C1, E4.2, E7.5) |
| `docs/architecture/**` | closure pages (C1, E7.3) |

**Set 2, STC-46 owns; STC-47 reads only.** `scripts/name_term_guard.py`, `scripts/name_term_hashes.txt`,
`scripts/files_you_own.py`.

**Set 3, STC-47 never writes.** `src/saved_character/mod.rs`, `apps/desktop/src/characterHub/LandingScreen.tsx`,
`README.md`, `crates/codex-pack/**`, `crates/formula-sheet/**`, `docs/packs/**`. No moved plan names the first two
(`grep -lE 'saved_character/mod|LandingScreen' $S/artifacts/epic_4/scout/*.md | awk 'END{print NR}'` prints 0, of 26).

**Set 4, STC-47 only.** Every other file of an STC-47 token (`hub`, `adapter`, `sheet`, `map`, `classcore`, `data`,
`builds`, `diff`, `sfcensus`; `decisions.md §5.5` and `§5.6`) and the package folder. STC-46 has written none of them
(the command above). A write by STC-46 here is a §3 stop for STC-47.
