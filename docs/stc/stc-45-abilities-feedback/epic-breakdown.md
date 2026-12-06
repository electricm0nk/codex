---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
artifact_type: epic-breakdown
date: 2026-12-03
status: planning — 85 cards at authoring
---

# STC-45 Epic Breakdown

## §0 Parallel / serial map (read this first)

**Amended 2026-12-05 by E3.MC attempt 2:** 91 cards on the board with E6.10 (found by E3.MC attempt 2; lane `systems`). **Amended 2026-12-05:** 90 cards on the board before that (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`):
the 28 cards of Epic 4 and E6.5 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`). The history of the count below is kept.

85 cards at authoring, 119 on the board with E8.13 (found by E8.MC), 118 before that with E3.17, E3.18 and E8.12 (found by E3.MC), 115 before that with E8.11 (found by E2.13; added to `kanban.md` without this count), 114 before that with E3.16 (found by E3.12), 113 before that with E2.13 (found by E2.12), 112 before that with E3.14 and E3.15 (found by E3.6), 110 before that with E2.12 (found by E2.6), 109 before that with C5 (found by E5.MC) (E6.6 – E6.9 deferred by the operator on 2026-12-04, `decisions.md §4`), 112 before that with E2.11 (found by E2.4) and the added E8.7, E8.8, E8.10 (first numbered E8.9; found by E8.1), E3.9 (found by E3.3), C2 (the lead, `decisions.md §11d`), C3 (the lead, `decisions.md §11e`), C4 and E3.10 (found by E0.MC), E5.7 (found by E5.6), E3.11, E3.12, E3.13 (found by E3.4), and E4.13a – E4.13n (14 cards, found by E1.7: one per group of mechanisms of the difference table) (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`). `kanban.md` carries the same values
per row and is what the script reads.

| Epic | Cards | Parallel? | Tier | Notes |
|---|---|---|---|---|
| **C — package and chores** | C0, C1 (and the added C2 – C5) | C0 first (lead); C1 yes-after-C0 | lead; sonnet | C0 pushes nothing new (the branch is on origin); it runs the pre-launch list and writes the run script. C1 writes the version files and the pointer |
| **E0 — instruments and censuses first** | E0.1 – E0.10, E0.P, E0.MC | yes-after-C0: lane `main` (E0.1 → E0.2 → E0.3 → E0.4), lane `import` (E0.5 → E0.8 → E0.9), lane `engine` (E0.6 → E0.7 → E0.10); then E0.P, E0.MC | sonnet for E0.1, E0.2, E0.4; opus for the rest | The censuses run no build except E0.7 and E0.10 (1 cargo slot each). E0.4 holds all three slots and the `gate` token |
| **E1 — the import test set and the comparison** | E1.1 – E1.7, E1.MC | lane `tests`, serial; starts after C0, beside E0 | opus | E1.4 and E1.5 run PCGen (Java, not cargo; about 45 s per file). E1.7 writes the population E4.13 clears. **Run A ends at E1.MC** |
| **E2 — counts, adds and picks** | E2.1 – E2.10 (and the added E2.11, E2.12, E2.13), E2.MC | lane `engine`, serial; yes-after-E1.MC, beside E3 and E5 | opus | Three chains in one lane because all touch `ability_budget.rs` and `abilities.rs`: sites (E2.1 → E2.4), adds (E2.5 → E2.8), repeats (E2.9 → E2.10). Cards that touch a hot file hold its token |
| **E3 — gear and weapons** | E3.1 – E3.9, E3.MC | lane `gear`, serial; yes-after-E1.MC | opus | E3.3 – E3.6 are engine cards under `src/rules_core/`; E3.7 and E3.8 show the numbers. E3.1, E3.2, E3.9 hold `hub`. E3.9 was found by E3.3 (discovered) and runs after E3.6, before E3.7. E3.11 – E3.13 were found by E3.4 (the damage-ability census rows no rule applies yet); E3.14 and E3.15 by E3.6 (the thrown line and two weapons in hand, both `hub`); E3.16 by E3.12 (a bow's Strength penalty and the composite -2 attack, `hub`); E3.17 and E3.18 by E3.MC (a firearm's misfire stated as `FUMBLERANGE`, which needs the `data` token; a slow test red since E3.14, `hub`) |
| **E5 — one editor** | E5.1 – E5.6 (and the added E5.7), E5.MC | lane `editor`, serial; yes-after-E1.MC | opus | Frontend only until E5.6 (print). E5.4 holds `sheet` |
| **E8 — spells** | E8.1 – E8.9 (and the added E8.10 – E8.13), E8.MC | lane `spells`, serial; yes-after-E1.MC; E8.4 also waits for E2.6 | opus | E8.3 holds `sheet`. E8.6 writes `print/blocks/spells.rs`; no other card does. E8.7 – E8.9 were found by E8.1 (discovered); E8.7 and E8.8 write engine code under `src/rules_core/pilot_compute/`, beside lane `engine`; E8.12 was found by E3.MC (E8.5's item spell lines left the corpus sweep and the rule package check red) |
| **E4 — the import** (all 28 cards moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not on the board) | E4.1 – E4.13, E4.MC | lane `import`, serial; yes-after-E2.MC and E3.MC | opus | **E4.13 is a population card:** E1.7's table has 77 mechanisms; 63 of them had no card and are the 14 cards E4.13a – E4.13n (`artifacts/epic_1/e1.7/mechanisms.tsv` names the card of each), serial after E4.12, before E4.13. **Run C** |
| **E6 — Starfinder and Cyberpunk RED** | E6.1 – E6.4, E6.MC, and the added E6.10 (E6.6 – E6.9 deferred by the operator, 2026-12-04; E6.5 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`)) | lane `systems`, serial; yes-after-E2.MC, beside E4 | opus | E6.2 changes the shared ability code E2 finished, so it waits for E2.MC |
| **E7 — closure** | E7.1 – E7.5 | no, lane `main` | opus | The order is binding (`workflow-instruction.md §11`) |

**Tokens (script-held, one holder at a time):** `gate` = `scripts/verify.sh`, `scripts/verify-baselines.env`,
`.github/workflows/**`. `hub` = `apps/desktop/src-tauri/src/character_hub.rs`. `sheet` =
`apps/desktop/src/characterHub/CharacterSheet.tsx`. Cargo semaphore = 3.

**Runs:** A = C, E0, E1. B = E2, E3, E5, E8. C = E6 (was "E4, E6"; E4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`)). D = E7. (`scope-draft.md §6`.)

**A discovered card** is added to `kanban.md`, this table, and the count in `acceptance-and-verification.md` G-CL
in one commit. The script reads the board at every step (E0.3), so it is dispatched without a new script.

## Epic C — package and chores

### C0 — launch (lead)
Run `workflow-instruction.md §1` and paste each output. Run the placeholder gate (§9). Copy
`../stc-44-test-and-package-hygiene/artifacts/cycle_0/gen_workflow.py` and `workflow.template.js` to
`artifacts/cycle_0/`, set the package path, the nine phases and the three tokens, and generate `workflow.js`.
Record every `decisions.md §12` default the operator overruled.
**Acceptance:** `python3 -I docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/gen_workflow.py` prints
`85 cards`; `awk '/agent\(/ && !/model:/' docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/workflow.js`
prints nothing.

### C1 — version and pointer (sonnet; no cargo)
Set `0.45.0` in `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json`,
`apps/desktop/src-tauri/Cargo.toml` and the lock files those change. Point `docs/stc/current-release.json` at this
package's `release-notes.md` (`"tranche": 45`). Replace `release-notes.md` with interim notes that hold the
sentinel `STC-45 INTERIM NOTES`.
**Acceptance:** `node -p "require('./apps/desktop/package.json').version"` → `0.45.0`;
`python3 tools/release/resolve_release_notes.py --repo-root .` → this package's `release-notes.md`.

### C2 — the "retire in 0.46" markers say 0.47 (sonnet; no cargo) — added by the lead, `decisions.md §11d`
The operator moved the legacy wire values to version 0.47. Change every live marker: the six `"retire in 0.46"`
values in `scripts/package_name_guard.py`, the same strings in `scripts/package_name_guard_baseline.json` (re-made by
the guard's own baseline command, not by hand), `scripts/tests/test_package_name_guard.py` (test first: it must fail
on 0.46), the three comments in `scripts/release/write_release_manifest.py`, the comment in
`apps/desktop/src/update/parseUpdateManifest.test.ts`, and the line in `docs/architecture/release-pipeline.md`
("stay through 0.46 and retire in 0.47"). No behaviour changes. Closed packages keep their text.
**Acceptance:** `git grep -n -i -E "retire[sd]? in 0\.46|0\.46 (stops|writes)" -- scripts apps src docs/architecture | awk 'END{print NR}'` → 0;
`python3 -m pytest scripts/tests/test_package_name_guard.py -q` passes; `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` exits 0.

### C3 — the test guest is the fast lane (opus; cargo 1; gate) — added by the lead, `decisions.md §11e`
The operator: the guest `test-01` is **a** place where tests run, the fast lane, not the only lane; and it must be
used by default, not by memory. Build the mechanism:
(a) **One door.** New `scripts/run_tests.sh` (+ `scripts/tests/` test, test first; inventory row). It takes a test
command (a `cargo test …`, `npm test`, a `scripts/verify.sh` mode, a UI smoke run) and the tree it runs for. It
tries the guest first: it takes the guest lock (one run at a time; `mkdir` lock on this box with the holder and
a start time; a lock older than its limit is reported, never stolen in silence), syncs the pushed SHA to the guest,
runs the command there, and brings back the log and a result file (host, SHA, command, exit code, seconds). If the
guest is held or does not answer in 20 s, the same command runs here under the 3-cargo limit, and the result file
says `host: local` with the reason. Either way the caller gets the real exit code.
(b) **The guest keeps its build cache between runs.** It is wiped only when the caller passes `--clean` (the merge
checks and E7.1 do). The wipe uses the webhook reset (`decisions.md §11e`): read the Vault entry fresh, strip whitespace from `url`,
`POST {}` to it with the header named by `header` set to `integration_token`. The answer is 204 in every case: a
response header `X-Semaphore-Task-Id` means the reset started; without it the script stops and reports (no retry
loop). Then it waits for the guest's SSH host key to change and removes the old key from `known_hosts` before it
logs in. It does not reset while a `Deploy terminus KVM host` run is in progress. The secrets are read at run
time and are never printed, logged or written to a file in the repo; the `token` field is not used. The guest's address and the Vault path come from the environment or a config file outside the
repo's code paths, never a literal in a script.
(b2) **Two guests (`decisions.md §11e`, 2026-12-04).** `test-01` (ssh port 2222, reset field `url`) and `test-02`
(port 2223, reset field `url2`) are both fast lanes. The door has one lock per guest and takes the first free
guest; when both are held or do not answer it runs local at once (it never waits for a guest). The run script gets
one slot per guest (slots four and five). `--usage` counts runs per guest. Results are copied back to this box;
no lab credential is put on a guest.
(c) **It is the default, by mechanism.** `scripts/verify.sh` goes through the door unless `--local` is given. The
dispatch prefix (`workflow-instruction.md §2.1`) tells every agent to run its tests through the door. The run
script (`artifacts/cycle_0/workflow.template.js`) gets a fourth slot, `guest`: a card that holds `cargo: all` takes
the guest slot instead of all three local slots when the guest answers, so the lanes here keep going during a
merge check. `receipts.md §2` "Build scope verified" names the host.
(d) **Use is counted.** `scripts/run_tests.sh --usage` prints, from the result files, runs on the guest / runs
local / local-by-reason, with the time range. A run that went local while the guest lock was free is a defect the
count shows (`local: guest free` must be 0).
Measure first and put it in the receipt: the guest's vCPU and RAM (`nproc`, `free -g` over ssh), and one sample
timing (one crate's tests) on the guest and here, on a quiet box. Do not run a full sweep as the proof.
**Acceptance:** the script's tests pass (a fake guest that answers; one that is held; one that is down); a real
run of one crate's tests goes to the guest and its result file says `host: guest` with the pushed SHA; with the
guest lock held the same run goes local and says why; `scripts/run_tests.sh --usage` prints the three counts;
`bash scripts/verify.sh --quick` goes through the door; no token, URL alias or task object is in any log or in the
commit (`git show --stat` and a grep the receipt quotes).

### C4 — the 0.45 bump reaches every version surface; the slow list check joins the quick set (sonnet; cargo 1; gate) — found by E0.MC
Two reds of the full gate at `8014cb24d7` (`artifacts/epic_0/E0.MC_cycle_receipt.md`), both needing the `gate` token.
(a) **The version bump C1 left half done, in ONE commit** (the rule in `apps/desktop/src/release/buildVersionTriple.test.ts`):
`.github/workflows/publish-tester-release.yml` stamps `VERSION="0.45.${GITHUB_RUN_NUMBER}"` (it says `0.44.` today, so a
tester build would be numbered 0.44); the anchor in `buildVersionTriple.test.ts` says `0.45.`; the seven files of
`FIXTURE_FILES` in `apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts` carry `Codex 0.45.0-test`
(re-grep `0\.44` under `apps/desktop/src`; 12 lines in 8 files at `8014cb24d7`).
(b) **A slow test with no list row cannot land.** `scripts/verify.sh` gets a quick-set stage that runs
`python3 scripts/slow_tier.py check` (no cargo), with its self-test row; two cards added an `#[ignore = "slow"]` test
with no row in `scripts/slow-tier.tsv` and the full gate's `slow` stage then ran nothing.
(c) `scripts/verify-baselines.env`: the five floors the same run printed as stale are set to that run's measured
values or newer ones from this card's own run (`BASELINE NOTES` in `artifacts/epic_0/e0.mc/verify_full.log`).
**Acceptance:** `cd apps/desktop && npm test` → every file passes; `bash scripts/verify.sh --quick` green with the new
stage in its list; the new stage fails on a fixture tree that holds an unlisted slow test.

### C5 — the smoke runner fails a row whose native folder pick lands outside the run's data root (opus; cargo 1) — found by E5.MC
The key `ui-smoke-nativefile-typed-into-app` fired 3 times in Epic 5 (E5.3 twice, E5.4 once;
`artifacts/epic_5/E5.MC_cycle_receipt.md`): `chooseInNativeFileDialog` in `apps/desktop/scripts/ui-smoke/run.mjs`
types the folder path, the keys reach the app instead of the GTK chooser, the chooser accepts its default folder, and
the app makes a campaign folder outside the isolated data root (twice under the home folder in E5.3). The real-store
fingerprint does not see it: it covers the character store only. Build the control (`AGENTS.md` rule 8), test first in
`apps/desktop/scripts/ui-smoke/lib/` (inventory row): after a `nativefile` step that picks a folder, the runner reads
the path the app took (the campaign path the screen shows, through the probe) and, when it is not under the run's
data root, fails the row with both paths in the reason, removes the folder only if every file in it is newer than
the run's start, and exits non-zero. Then find why the keys miss the dialog and fix that if one cycle allows; the
control stays either way. No row's expected text changes.
**Acceptance:** the new unit test fails before the change and passes after; a run of `campaign-create`,
`campaign-map-pin` and `campaign-wiki-page-type-save-reopen` is green; `ls -A ~` is equal before and after it.

## Epic 0 — instruments and censuses first

### E0.1 — the wait helper (sonnet; no cargo)
New `scripts/wait_for.py` and `scripts/tests/test_wait_for.py` (test first). It waits on one of: a pid, a file
that grows, a `gh` run id. It **refuses to start** when the watched thing does not exist. It **always** has a time
limit. At the limit it prints the state and exits 3. Add the test's inventory row.
**Acceptance:** `python3 -m pytest scripts/tests/test_wait_for.py -q` passes; `python3 scripts/wait_for.py --pid 999999 --limit 5; echo $?` → non-zero at once, with "does not exist".

### E0.2 — the busy mark in timing (sonnet; no cargo)
`scripts/test_timing.py` samples `pgrep -x cargo` during the run (today only before, `:166`, `:219`) and writes
`"busy": true` in the JSON when a sample is above 1. Test in `scripts/tests/test_test_timing.py`.
**Acceptance:** the new test fails before the change and passes after; the JSON of a run on a quiet box holds `"busy": false`.

### E0.3 — the run script reads the board; the closure list runs first; the receipt names its scope (opus; no cargo)
Three mechanisms from the STC-44 retrospective (§6 items 1, 4, 5):
(a) `artifacts/cycle_0/workflow.template.js`: before each dispatch wave the script calls one `sonnet` agent that
returns the board's rows as JSON (schema-checked), and dispatches from that answer, not from a list written at
generation time. (b) The dispatch prefix runs `python3 scripts/files_you_own.py <the card's symbols>` before the
agent's first write and saves the output to `artifacts/<epic>/<card-id>/files_you_own.txt`; the card's
`epic-breakdown.md` section names the symbols on a `Symbols:` line. (c) `receipts.md §2`: the `Figures` line and
the `Build scope verified` line each carry the command and its scope (`--workspace` or not).
**Acceptance:** a board row added after generation is dispatched in a dry run (the receipt shows the dry-run log);
`awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js` prints nothing; `grep -c 'files_you_own.py' workflow-instruction.md` ≥ 2.

### E0.4 — the six stale baseline values (sonnet; cargo all; gate)
`scripts/verify-baselines.env` holds six values that are behind the measured ones (STC-44 `artifacts/epic_5/E5.1_cycle_receipt.md`:
`ROOT_LIB_TESTS`, `ROOT_FULL_TESTS`, `INGEST_FULL_TESTS`, `INGEST_TEST_BINARIES`, `DESKTOP_TESTS`,
`FRONTEND_TEST_FILES`). Re-measure with `bash scripts/verify.sh --show-actuals`; write the measured values; a
second count (awk over the test logs) agrees for each.
**Acceptance:** `bash scripts/verify.sh --show-actuals` prints no line where the baseline differs from the actual for those six names.

### E0.5 — the book census (opus; no cargo)
New `scripts/book_census.py` (+ test, on a fixture tree), based on `scripts/census_independent.py`, which today
leaves out `paizo/player_companion` and adventure paths on purpose (`_exclusion_reason`, `:303-330`). It walks
every folder with a `.pcc` under `$PCGEN_CORPUS_ROOT/pathfinder/`, maps each to our folder through a **mapping
table** (`scripts/supersession_register_gate.py` `BOOK_DIRS`; not by name), and counts per kind (equipment,
feats, spells, classes, races, class features) the rows PCGen has and the records we hold. Output:
`artifacts/epic_0/book-census.tsv`, one row per PCGen book: publisher, line, folder, mapped folder or `none`,
rows per kind, held per kind. It names the books that each committed test character needs (filled by E1.4).
**Acceptance:** `python3 scripts/book_census.py --check` exits 0; the row count equals
`find "$PCGEN_CORPUS_ROOT/pathfinder" -name '*.pcc' | awk 'END{print NR}'` or the difference is named; our 37
book folders each map to exactly one row.

### E0.6 — the class spell list census (opus; no cargo)
For every spellcasting class in our data, list the spells PCGen gives the class (from the pinned data's spell
`CLASSES:` lines, every book) and the spells our engine accepts for it (the 12 `*_SPELL_LIST` tables,
`class_spell_levels::class_spell_level`, and each class's `unmet_*_known_spell_conditions` rule). Output:
`artifacts/epic_0/class-spell-lists.tsv`, one row per (class, spell): PCGen level, our level or `absent`, the
book. The per-book `SPELL_LIST.json` rows carry no class, so they cannot answer this; the census says which
source can.
**Acceptance:** the six Olaf spells (Allegro, Blistering Invective, Chord of Shards, Compel Hostility, Masterwork
Transformation, Tap Inner Beauty) are rows with a Bard level from PCGen and `absent` on our side; the file has a
count line per class with its command.

### E0.7 — the multiclass member census (opus; cargo 1)
A slow-tier test that asks `multiclass_fold::multiclass_mix_rejections` about every class we hold, at each level
1 to 20, as one member of a two-class mix, and prints each rejection with its reason
(`MULTICLASS_CLASS_UNSUPPORTED`, `SAVE_SHAPE_UNKNOWN`, `SAVE_SHAPE_DEGRADED`, `SAVE_SHAPE_UNRECOGNIZED`,
`PRESTIGE_REQUIRES_BASE_CLASS_LEVELS`). Output: `artifacts/epic_0/multiclass-members.tsv`.
**Acceptance:** the test runs and prints a count per reason; Skald and Shifter rows are present; the total number
of (class, level) pairs is printed with the count of classes it used.
Symbols: `multiclass_mix_rejections`, `is_supported_multiclass_mix`.

### E0.8 — the `.pcg` line census (opus; no cargo)
For every line kind in PCGen's own test characters and in the local samples (read through `CODEX_SAMPLE_DIR`,
never copied), list where `crates/codex-ingest/src/pcg_import/map.rs` `MAPPING` sends it and which app field
holds that kind of thing. Output: `artifacts/epic_0/pcg-line-routing.tsv`: line kind, count, today's target, the
right target, verdict (`right`, `custom-wrong`, `dropped`, `custom-right`).
**Acceptance:** `LANGUAGE`, `CHARACTERBIO`, `CHARACTERDESC`, `NOTE` are rows with verdict `custom-wrong` (E0.8 corrected
`DESC`: no `.pcg` line starts `DESC:`; it is a tag on `ABILITY` lines, and PCGen's description line is `CHARACTERDESC`); the receipt
states the file count it read and that no sample content is in the output (kinds and counts only).

### E0.9 — the equipment name census (opus; no cargo)
Two lists over every equipment row the catalog serves (`equipment_resolver::equipment_catalog_rows`):
(a) rows whose `name` is not the PCGen name of the same key (the "Potion" and "Light Wooden Shield (Base)" kind);
(b) for every equipment line in the `.pcg` files of E0.8, whether `catalog.rs` `equipment_key` matches it, and if
not, whether the item is in the pinned PCGen data and in which book. Output:
`artifacts/epic_0/equipment-names.tsv` and `equipment-unmatched.tsv`.
**Acceptance:** `Potion of Cure Light Wounds` and `Darkwood Buckler` are rows of list (a); `Spider-silk Bodysuit`,
`Estoc` and the Mulberry Pentacle ioun stone are rows of list (b) with their book; each list has a count line.
*Corrected in E0.9:* the one E0.8 line that holds an estoc carries a player's own name on BASEITEM
`Longsword (Base)` (the estoc is named only in its SPROP text), so `equipment_key` matches it to the base row: it is
the `Longsword (Base)` row of status `matched to a base record`, and the estoc's book (Melee Tactics Toolbox) is in
the receipt. The Mulberry Pentacle line is the `- Cracked` stone (Seekers of Secrets).

### E0.10 — re-run the class-feature census; the table of counted things (opus; cargo 1)
Run the census and commit its output as `artifacts/epic_0/class-feature-census.txt`. Correct
`content-unit-inventory.md` where a baseline moved, with a `scripts/retro.py correction` per moved figure.
**Acceptance:** `cargo test --locked -j 8 --lib ability_budget_class_features_census_every_class_granted_choice_site -- --ignored --nocapture`
quotes `1 passed`; the unreachable rows are counted by cause with `awk`, and the counts are in
`content-unit-inventory.md §1`.

### E0.P — the run plan (opus; no cargo)
Write `artifacts/epic_0/run-plan.md`: for each of runs A to D, the cards, the measured cost of one unit (one
PCGen export, one import comparison, one book, one full suite), and the projected length. A projection past
7 days stops the launch of that run (`workflow-instruction.md §12.2`).
**Acceptance:** every figure in the plan has its command; the four projections are present.

### E0.MC — merge check for Epic 0 (fable; cargo all)
`workflow-instruction.md §10`. Re-run each census `--check`. DoD row 15: the seven process changes each exist with a test or a schema field.
**Acceptance:** G-E0 in `acceptance-and-verification.md`.

## Epic 1 — the import test set and the comparison

### E1.1 — PCGen exports every printed value (opus; no cargo)
Extend `scripts/oracle_harness/sheet-totals.txt.ftl` (weapon lines at `:86-93`; no range token today) and
`pcg-gear.txt.ftl` so the export holds, for every weapon: name, each attack of the full attack, damage, critical
range and multiplier, range increment, and for firearms misfire and capacity; and every other value our printed
sheet shows (AC with its parts, saves, skills, spells per day, DCs, speed, carried weight). Add a PDF: one run of
`scripts/pcgen-run-character.sh` with PCGen's own PDF sheet per character, kept beside the text export.
**Acceptance:** for PCGen's four Pathfinder test characters the export holds a `RANGE` line per ranged weapon and
one attack value per iterative attack; `file <character>.pdf` says PDF for each. The receipt lists every value
the printed sheet shows that PCGen cannot export, by name.

### E1.2 — the comparison compares every value and only goes down (fable; cargo 1)
`crates/codex-ingest/tests/pcg_import_parity.rs` and `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`:
compare every exported value (today: first attack number only, `number()` `:77-89`; a weapon Codex lacks is
dropped, desktop `:184`). A value Codex does not have is a difference, not a skip. The ledger keeps one allowed
reason only: `ruled` (a rule difference the operator ruled on, with the ruling's section). `fixable` no longer
passes. The test fails when the difference count is above the committed number in
`tests/fixtures/pcg_characters/difference-count.txt`, and that number is never raised by a card.
**Acceptance:** with the count file set to the measured number the two tests pass; with one extra injected
difference they fail and name it; `awk` over the ledger finds no `fixable` row.
Symbols: `PF_DESKTOP_TOTALS`, `pcg_import_parity`.

### E1.3 — the builds (opus; no cargo)
`tests/fixtures/pcg_characters/builds.tsv`: one build per Pathfinder 1e class we hold (the class list from
`data/sheet_rules/*/class/`), each from a build that people really play, with its source link; level from a
seeded generator (`--seed` recorded; range 1 to 20); at least 6 multiclass builds, one of them Skald/Shifter; one
drow; containers in at least 3; every one of the 16 `BodySlot`s filled on every character at level 3 or above;
magic or special-material armour and weapons, not plain starting gear. No text is copied from a build page: the
row holds class, level, race, feats, gear names and the link.
**Acceptance:** `python3 scripts/oracle_harness/check_builds.py` (*new*, with a test) exits 0: one row per class,
≥ 6 multiclass, ≥ 1 drow, the slot rule, a link per row.

### E1.4 — make the characters in PCGen (opus; no cargo)
A generator in `scripts/oracle_harness/` (the pattern of `charbuild_remainder_generate.py` `write_pcg`) turns each
`builds.tsv` row into a `.pcg`, loads it in the pinned PCGen, and commits the `.pcg`, its value export and its
PDF under `tests/fixtures/pcg_characters/<slug>/`. A build PCGen refuses is fixed in the row, not left out.
Fill E0.5's "books a test character needs" column.
**Acceptance:** `ls tests/fixtures/pcg_characters/*/*.pcg | awk 'END{print NR}'` equals the row count of
`builds.tsv`; PCGen's export for each has no error line; the licence of every file is ours (made by our script).

### E1.5 — Drizzt Do'Urden in PCGen (opus; no cargo)
Build him from the 3rd edition printing, converted to Pathfinder 1e (`decisions.md §10`, D-7): class levels, the
two scimitars, the armour, the figurine. Where Pathfinder has no such thing, the build row says so; E4.12 adds it
through the Custom tab. Commit `tests/fixtures/pcg_characters/drizzt_dourden/` with the `.pcg`, the export, the
PDF and `conversion-notes.md` (each choice, one line; no copied text).
**Acceptance:** PCGen loads the file with no error line; `conversion-notes.md` has one line per choice.

### E1.6 — the local samples check (opus; cargo 1)
One test per workspace that reads `CODEX_SAMPLE_DIR` (unset = skipped and **said so in the output**, never a
silent pass) and imports every `.pcg` under it, printing per file: saved or not, and each "Import Errors" line.
A small `.pcg` we write ourselves, with the Skald/Shifter shape, is the committed fixture for the same path.
No sample file, name or content enters the repo or a receipt; receipts carry counts.
**Acceptance:** with `CODEX_SAMPLE_DIR=$HOME/workspace/outbox/codex/samples` the test prints 38 file results;
without it the output holds `skipped: CODEX_SAMPLE_DIR is not set`.

### E1.7 — the baseline difference table (fable; cargo 1)
Run E1.2's comparison over every committed character and write
`artifacts/epic_1/difference-table.tsv`: character, value, PCGen, Codex, mechanism (one short name per cause).
Group by mechanism with counts. Each mechanism with no card becomes a card under E4.13 (added to the board in
this commit). Put each `codex-rule` row to the operator once, with the rule quoted, in `progress.md ## Operator
questions`; until a reply, the row counts as a difference.
**Acceptance:** the table's row count equals the comparison's printed difference count; every row has a
mechanism; every mechanism names a card id that is a row of `kanban.md`.

### E1.MC — merge check for Epic 1; closes Run A (fable; cargo all)
`workflow-instruction.md §10`, and the Run A report with the re-measured projections of runs B and C.
**Acceptance:** G-E1.

## Epic 2 — counts, adds and picks

### E2.1 — a redacted identifier keeps a neutral name (fable; cargo 1)
Today the whole token value becomes `[redacted PI]` (`enrich_class_raw_tokens.rs:86-96` `screen_field_value`;
`cache_gen/enrich_raw_tokens_shared.rs:129`; `cache_gen/class_feature.rs:1138`, `:1180`;
`pcgen_import/member_typing.rs:224`). Change the redaction so that only the Product Identity word is replaced by
its neutral key (`codex_neutral_name::neutral_key`, the existing precedent), in the four value shapes the census
names: a `<Class>LVL` counter, a pool category name, a type tag, a record name. Edit the data in place by script
from a map file; never regenerate the corpus (`decisions.md §13`).
**Acceptance:** the PI guards still pass (`cargo run --locked -p codex-ingest --bin declared_pi_shipping_audit`;
`bash scripts/verify.sh --only pi-sweep --only declared-pi-audit`); no blacklist term appears in a changed value
(the 5th audit, `acceptance-and-verification.md` G-W5).
Symbols: `screen_field_value`, `scrub_name_pi_tokens`, `redact_concatenated_blacklist_tokens`, `screen_member_tags`, `neutral_key`.

### E2.2 — the converter and the readers accept the neutral name (opus; cargo 1)
`sheet_rule/table.rs:349` and `convert.rs:1486`, `:1497` refuse a redacted token. With E2.1 the token is a
neutral name: convert it. Update the readers: `class_feature_vars.rs:340`, `pool_pick.rs:160`, the census causes
(`ability_budget.rs:2333`, `:2752`, `:2756`, `:2904`), `sheet_rule_convert_gate.rs:431`, `:487`, `:550`.
**Acceptance:** the census prints 0 rows with cause `PI redaction:` (35 at baseline).

### E2.3 — the seven converter sites (opus; cargo 1)
Six sites whose grantor is not converted, and the one chain that reaches no class ("Haunted Implement ~ Trickster
Spirit"). Each is converted, or shown with its source line to be unreachable in PCGen too, in which case it
leaves the census population with that proof in the fixture.
**Acceptance:** the census prints 0 rows with cause `converter:`.

### E2.4 — the six engine-gate sites (opus; cargo 1)
Each gate that no character can meet is fixed in the engine (the variable is declared and contributed), named by
`converted_gate_cause` (`ability_budget.rs:2303`).
**Acceptance:** the census prints 0 `unreachable` rows; `UNREACHABLE_CARDS` (`:2596-2600`) is removed with its
doc comment (`:2297-2302`).
**Amended by the lead, 2026-12-04 (`decisions.md §12` D-25), after attempt 1 closed 2 of 6 sites:** E2.4 closes when
(1) the two sites whose gate reads a fact the character does not carry (Divine Hunter ~ Otherworldly Companion: the
deity's and the character's alignment; Companion Andoren Falconry: the companion's race) are open to pick, their
prerequisite prints as a rule beside the choice, and the census counts them in a state named `printed rule` with the
fact named (a general rule in the engine for a gate on an uncarried fact, not two special cases); (2)
`UNREACHABLE_CARDS` names no site as `E2.4`: Resonant Power ~ Physical Enhancement is named `E2.9` and Vow Monk is
named `E2.11`; (3) the census passes with 2 `unreachable` rows, each with an open card. The list and its doc comment
leave with E2.11.

### E2.5 — Custom tab adds for feats and ability pools (opus; cargo 1; hub)
New grant targets in `validate_custom` (`character_custom.rs:293-327`) and `GRANT_TARGETS` (`customModel.ts:159-163`):
a feat (`feat_budget`), and an ability pool pick by sub-tab. Many rows are allowed; each has an amount and a
note. The amount feeds `feat_budget_for` (`character_hub.rs:951`; callers `:5357`, `:1020`, `:2108`;
`character_ledger.rs:373`, `:764`) and `budget_at_root` (`abilities.rs:151`) and `ability_budget_now`
(`character_hub.rs:1035`), the way `imported_favored_bonuses` (`abilities.rs:143-147`) already feeds a grant
into a budget.
**Acceptance:** a test adds one feat past the budget and is refused; adds a `+1 feat` grant; the same add is
admitted with no override flag; removing the grant shows the character one over its maximum.
Symbols: `validate_custom`, `feat_budget_for`, `budget_at_root`, `GRANT_TARGETS`.

### E2.6 — spells and skill points are policed in the backend (opus; cargo 1; hub)
(a) Spells: for a caster who **knows** spells (the Sorcerer kind), a spell above the known count at its level is
refused. A **spellbook has two ways in** (`decisions.md §11a`). "Add to spellbook" is refused above the class's
per-level number (`book_limit`, `character_ledger.rs:297`; no refusal today) and for a spell level the
character cannot cast now. "Copy from a spellbook" is never refused for count or level; the spell must be on
the class list. Each saved spell records its way in, and a file saved before this card reads as "add". The `spellsOutsideClassList` switch no longer admits a spell above the known count
(`pf1_adapter.rs:1508-1510`). A Custom add `+N spells known at level L` raises the count. (b) Skill points: the `skill_points` grant is applied in the
backend, not only in `customModel.ts:286`, `:304`; a save with more ranks than the total is refused.
**Acceptance:** tests for each class from `grep -rn "unmet_.*_known_spell_conditions\b" src/rules_core/pilot_compute | grep "fn "`
one over is refused; with the add it is admitted; with only `spellsOutsideClassList` on it is still refused.
Wizard tests: "add" one above the per-level number is refused; "add" a spell level not yet castable is
refused; "copy" admits both, and 50 spells of one level; a character saved before this card loads.

### E2.12 — the known count for the ten casters no engine rule polices (opus; cargo 1) — discovered by E2.6
E2.6 raised and policed the known count of the 7 classes with an engine rule
(`grep -rn "unmet_.*_known_spell_conditions\b" src/rules_core/pilot_compute | grep "fn "`). Ten more classes state a
spells-known table in `class_casting_tables.rs` (`Known::Table` or `Known::PerImplementSchool`) and no rule refuses a
spell past it: summoner, guardian_naga, sorcerer_cleric_arcane, spirit_naga, medium, mesmerist, occultist, psychic,
psychic_detective, spiritualist (`grep -o 'caster("[a-z_]*",[^;]*Known::[A-Za-z]*' src/rules_core/pilot_compute/class_casting_tables.rs | sed -E 's/caster\("([a-z_]*)".*Known::([A-Za-z]*)/\1 \2/' | awk '$2!="None" && $1!~/^(sorcerer|bard|skald|oracle|inquisitor|hunter|bloodrager)$/' | awk 'END{print NR}'` → 10).
None of them has a hub class list (`class_spell_list_entries` returns `None`), so no spell of theirs has a level to
count. A rule needs the class's list (E0.6's `artifacts/epic_0/class-spell-lists.tsv`) and the known table, and reads
`granted_spells_known` as the seven do.
**Acceptance:** for each of the ten (or the bestiary three ruled out of the roster by the operator, quoted), one
spell over its known count is refused; with a `spells_known:<class>:<level>` grant it is admitted; with only
`spellsOutsideClassList` on it is still refused. The Custom tab's `GRANT_TARGETS` lists the class.

### E2.13 — a class chassis for the four tabled casters the hub cannot hold (opus; cargo 1) — found by E2.12
E2.12 gave all ten a class list and a known-count rule (`class_casting_tables::diagnose_tabled_caster_known_counts`,
its test covers the ten). Four of them reach no class chassis: guardian_naga and spirit_naga (corpus `TYPE:Monster`,
so `ClassChassis::is_conventional` is false), sorcerer_cleric_arcane and psychic_detective (no `TYPE`). The engine's
`class_chassis.unsupported` is claim-blocking, so `resolve_unified_pilot_snapshot` refuses every change to such a
character before any count (`artifacts/epic_2/E2.12_cycle_receipt.md`, the probe over all ten).
**Acceptance:** a Human of each of the four at the level its table first opens 1st-level spells (12, 10, 1, 1) saves
a change; E2.12's hub test (`pf1_adapter::tests::a_spell_past_the_known_count_of_a_tabled_caster_…`) runs over all
ten and passes; then E2.12's row is `complete`. Or the operator rules a class out of the roster (D-22's alternative,
quoted).
**Re-scoped by the lead, 2026-12-05 (`decisions.md §12` D-28); this replaces the acceptance above:** Psychic
Detective only, by its real path: an Investigator with the archetype whose record carries `TEMPLATE:Psychic Detective`
saves a change at the level its table first opens 1st-level spells, one spell past its known count is refused in the
hub, a `spells_known` grant admits it, and E2.12's hub test covers 7 of 10. No chassis number is made up. Guardian
Naga, Spirit Naga and Sorcerer/Cleric (Arcane) are not in this card: they wait on the operator's reply to the question
in `progress.md` (roster or host paths), and the hub test names the three with that reason.
**Ruling needed before dispatch (E2.12 attempt 3, 2026-12-05):** the pinned oracle forbids the "Human of each" build:
Guardian and Spirit Naga are `TYPE:Monster` with `PRERACE:1,Naga (…)`; Sorcerer/Cleric (Arcane) and Psychic Detective are
`VISIBLE:NO` with no `HD`, BAB or save bonus (Psychic Detective is reached by the Investigator archetype's
`TEMPLATE:Psychic Detective`). A single-class chassis would be fabricated. The options are in
`artifacts/epic_2/E2.12_cycle_receipt.md`, attempt 3.

### E2.7 — the note prints on the math sheet (opus; cargo 1)
`print/blocks/math.rs:11-31` prints `row.derivation` only. Each grant's amount and note become part of the
derivation of the number they change (feat count, pool count, spells known, skill points, hit points, ability
score).
**Acceptance:** `print_pf_blocks` test: a grant with the note "GM granted after the big fight" prints that text
on the math sheet row of the number it changed, for all six targets.

### E2.8 — remove the two count switches; old files load (fable; cargo 1; hub; sheet)
Remove `IgnoreFeatBudget` and `IgnoreAbilityBudget` from every file in `technical-design.md §2.3`'s list (enum
`character_ledger.rs:114`, `:118`; fields `character_custom.rs:137`, `:146`; refusals `character_hub.rs:5357-5362`,
`abilities.rs:295-300`, `:339`, `:360`; print `blocks/mod.rs:104`, `:108`, `extras.rs:46`, `:50`; the TS files).
**A saved `ledger.json` that holds `"override":"ignoreFeatBudget"` must load:** the reader maps the two old
values to "no override" (D-2), with a test that loads a file written before this card.
**Acceptance:** `git grep -n -i 'ignoreFeatBudget\|ignoreAbilityBudget' -- apps src crates | awk '!/legacy/' | awk 'END{print NR}'`
→ 0 outside the one reader; the old-file test passes; `customModel.test.ts` counts 10 toggles.
Symbols: `OverrideFlag`, `Overrides`, `OVERRIDE_TOGGLES`, `withBudgetOverride`, `ignoreBudget`.

### E2.9 — a repeatable pick counts once per copy (opus; cargo 1)
`MULT:YES` sets `repeatable` (`convert.rs:2114`); `STACK` is dropped (`:2115`). Keep `STACK`. Where the rule
stacks, the effect counts once per copy: today `HeldSet.rules` is a map by rule id (`sheet_rule.rs:1747`), so a
second copy collapses. A census lists every `MULT:YES` record in the pinned data and whether ours carries the
mark.
**Acceptance:** a test takes the favored-class bonus hit point twice and reads +2; takes a `MULT:YES`,
`STACK:NO` pick twice with two different choices and reads both; the census prints 0 records where PCGen says
`MULT:YES` and ours is not repeatable.

**Added by the lead, 2026-12-04 (D-25):** the census site Resonant Power ~ Physical Enhancement (its gate needs three
copies of Transmutation Implement Focus) reads `reachable`, and its `E2.9` entry leaves `UNREACHABLE_CARDS`.

### E2.10 — a repeatable pick shows its count (opus; cargo 1)
`abilitySubTabModel.ts:101` makes one row per id and `AbilitySubTab.tsx:180` uses `key={row.id}` (two copies get
the same key). Show one row with "x2" and an add and a remove; the printed sheet
(`print/blocks/abilities.rs:31-45`) prints the count.
**Acceptance:** the model test and the print test show `x2`; a UI smoke row takes a pick twice and reads `x2`.

### E2.11 — the Monk's vow gate is converted; the unreachable-card list leaves (opus; cargo 1; writes `data/`) — found by E2.4
`Allow Vows` is a bare `CATEGORY:Internal` row that `CLASS:Monk.MOD` grants with `ABILITY:Internal|AUTOMATIC`; the
converter does not convert it (`data/sheet_rules/_defects/unresolved-references.json` names it), so the Vow Monk
gate is a `MissingRule`. Change the converter (`crates/codex-ingest/src/pcgen_import/sheet_rule/`) to convert a bare
Internal record that an AUTOMATIC grant names, and edit `data/sheet_rules` in place by script (never regenerate the
corpus), with the licence step. Count how many of the unresolved references are this shape, with the command.
**Added by the lead, 2026-12-04 (D-26):** also convert the Pathfinder `FOLLOWER:` companion modifier rows
(`crates/codex-ingest/src/pcgen_import/sheet_rule/companion_mod.rs` reads them for Starfinder only), so that
Companion Andoren Falconry has a grant; count the Pathfinder rows with the command. The census entry `no seed:` that
still names `E2.4` is this card's.
**Acceptance:** a test shows a Monk with Ultimate Magic can pick a vow; the census prints 0 `unreachable` rows;
`UNREACHABLE_CARDS` and its doc comment are removed.

### E2.MC — merge check for Epic 2 (fable; cargo all)
**Acceptance:** G-E2; DoD rows 1 to 4.

## Epic 3 — gear and weapons

### E3.1 — Drop keeps contents; Discard asks (opus; cargo 1; hub)
A test proves Drop (`move_equipment_copy_at_root`, `character_hub.rs:6761`, to `NotCarried`) keeps the contents
inside. Discard of a filled container (`discard_equipment_copy_at_root`, `:5924`) asks "Empty first?": Yes moves
the contents to Carried (today's behaviour), No discards all (new: `left_behind_stay` has no such path), Cancel
does nothing. The question uses the inline confirm of `GearScreen.tsx:186`.
**Acceptance:** three backend tests (Yes, No, Cancel) and one for Drop; a UI smoke row for the question.
Symbols: `discard_equipment_copy_at_root`, `take_pieces_at_root`, `forget_copy_in_sets`.

### E3.2 — an emptied container joins its stack (opus; cargo 1; hub)
A test: two identical sacks, fill one, empty it; `list_held_equipment_stacks_at_root` (`:6034`) returns one row
of 2. If the test passes on the pre-change tree, the card is `declined` with that proof and the lead closes it
as already true (`same_stack` `:6690`, `holds_anything` `:6059`).
**Acceptance:** the test passes; a sack with a different name or state stays its own row.

### E3.3 — iterative attacks (opus; cargo 1)
The engine has no iterative attack (reference pass, `decisions.md §14`). Add explanation rows for each attack of
the full attack from base attack bonus (+6/+1, +11/+6/+1, +16/+11/+6/+1), for table weapons
(`ground_per_weapon_combat_totals`, `feat_pillar_and_pool_aggregation.rs:2904`) and corpus weapons
(`corpus_weapon_attack_rows`, `pilot_compute_corpus.rs:811`). Print the rule; do not simulate a round
(haste, two-weapon and natural attacks are named in "Does not cover" unless E1.7 lists them).
**Acceptance:** Aonghus's first weapon reads three attacks, 5 apart; a base attack bonus of +5 reads one.

### E3.4 — the damage ability can change (opus; cargo 1)
`str_damage_modifier_for` (`damage_total.rs:417`) uses Strength only. A census lists every feat and class feature
in our data that changes the damage or attack ability (Slashing Grace, Fencing Grace, Dervish Dance, Starry
Grace, Agile property, Swashbuckler and Gunslinger Dexterity to damage, two-handed 1.5 times, off-hand half).
Each is a rule row the engine applies with its explanation.
**Acceptance:** the census is committed with its count; a test per row; Aonghus's Mourn reads `2d4+8`.

### E3.5 — the critical range (opus; cargo 1)
Improved Critical applies to table weapons only (`:3114-3129`); keen is not found. Apply both to every weapon
record, and never both at once.
**Acceptance:** Mourn reads `17-20 x2` on the tab and the printed sheet.

### E3.6 — range bands and firearm lines (opus; cargo 1)
`weapon_range_increment` (`damage_total.rs:1172`) exists. Add: the band table (−2 per increment; thrown 5
increments, projectile 10), and for firearms the touch-AC bands (first increment for early firearms), misfire and
capacity as data fields (today misfire is prose in `Special`, and capacity is absent; e.g.
`data/sheet_rules/ultimate_combat/equipment/rifle_pepperbox.json`), filled from the pinned data by script.
Firearm attack terms the difference table names (Gunslinger gun training) are rows here.
**Acceptance:** every record with the `Firearm` tag has misfire and capacity or is named in the receipt with its
PCGen line; the rifle reads `+18/+13/+8` at band 1 and 2 less per band.

### E3.7 — the Weapons tab shows them (opus; no cargo; sheet)
`WeaponRow` (`weaponsTabModel.ts:40-75`) gains the total to-hit, each iterative attack, the range increment and
the band table, the firearm lines. Every number is an engine explanation row, never re-derived in TypeScript.
**Acceptance:** `weaponsTabModel.test.ts`; a UI smoke row reads the three attacks and band 2 of the rifle.

### E3.8 — the printed sheet shows them (opus; cargo 1)
`weapons()` in `print/blocks/gear.rs:102` prints one attack and the increment. Print each iterative attack, the
band table and the firearm lines.
**Acceptance:** `print_pf_blocks` test; the lead reads the printed PDF of Aonghus's shape (the committed
Swashbuckler/Gunslinger build) and quotes the weapon block.

### E3.9 — a weapon's +N and copy rows reach each iterative attack (opus; cargo 1; hub) — discovered by E3.3
E3.3's rows `combat.weapon_iterative_attack.<weapon>.<n>` hold the engine's attack total less 5 per step. The desktop
adds a weapon's `+N` or masterwork bonus and a mis-sized copy's penalty to `combat.weapon_attack_bonus.<weapon>` only,
and files a copy's own `combat.weapon_attack_bonus.<copy_row>` (`push_weapon_attack_enhancement`, `character_hub.rs`).
Add the same terms to each iterative row of the weapon, and file a copy's iterative rows beside its copy row, so
attack 1 always equals the attack row the tab and the print read. The same holds for E3.6's range band rows
(`combat.weapon_range_band.<weapon>.<band>`, built from the iterative rows): each band's attacks take the terms too. E3.7 and E3.8 read these rows.
**Acceptance:** a desktop test: a `+1` weapon at base attack +11 reads three iterative rows, the first equal to its
attack row, each 5 apart; a second copy with another `+N` reads its own three.

### E3.11 — the attack ability can change (opus; cargo 1) — found by E3.4
E3.4's census (`scripts/damage_ability_census.py --check`; `artifacts/epic_3/e3.4/damage-ability-census.tsv`) lists 10
rules whose disposition is `open: the attack ability of a held weapon` (Swashbuckler Finesse, Champion's Finesse,
Inspired Finesse, Musketeer Instruction, Two-Weapon Finesse, Classically Trained, Sabre Fighting, Zen Archery,
Furious Huntress, Replace All with Wisdom), plus Dervish Dance's attack half and Swashbuckler Weapon Training's attack
half. Apply each in the attack rows (`ground_per_weapon_combat_totals`, `melee_attack_ability_modifier`, the corpus
path), with its explanation; move each census row's disposition to `applied`. A test per row.
**Acceptance:** the census reads 0 rows `open: the attack ability`; a swashbuckler 10 with Slashing Grace on a
masterwork longsword at base attack +11 and Dexterity 22 reads `+20` (Swashbuckler Finesse with Slashing Grace
puts Dexterity on it; Weapon Training +2; masterwork +1).

### E3.12 — class features, mythic feats and bows change the damage ability (opus; cargo 1) — found by E3.4
The census's 8 `open: the damage ability of a held weapon through a class feature or mythic feat` rows (Gun Training
Choice, Musket Training, Pistol Training, Crossbow Training Selection, the Unchained Rogue's Finesse Training and its
Weapon Choice, Weapon Finesse (Mythic), Guided Hand (Mythic)) and the 3 `open: a bow's Strength to damage` rows
(Composite Bow Strength Rating, Bowstr, Adaptive). Each needs the class feature's chosen weapon read from the input
(`ability_selections`) or the bow's rating from its copy. A rule row in `damage_total::DAMAGE_ABILITY_RULES` (or
beside it) per census row, with its test.
**Acceptance:** the census reads 0 `open:` damage rows; a gunslinger 5 with Gun Training (pistol) adds Dexterity to
the pistol's damage; a composite longbow (+2) with Strength +4 adds +2.
**After E3.4 attempt 2 (`9bcdcec998`):** 6 of the 11 are applied there (Gun Training Choice, Pistol Training, Musket
Training, Crossbow Training Selection, Finesse Training and its Weapon Choice; the gunslinger-5 pistol test is
`gun_training_adds_dexterity_to_the_chosen_firearms_damage`). Left, by mechanism: **3 bow rows** — the copy's rating
(`EQMOD BOWSTR|n`) is kept as text in the equipment-sets file and reaches `damage_total` only through
`character_hub.rs`'s `copy_facts` call, so this card needs gate `hub`; **2 mythic rows** — no input can hold them
(the mythic feat's KEY is the base feat's, and no input records a mythic tier), so they need a scope ruling.

### E3.13 — attacks with no weapon row get one (opus; cargo 1; hub) — found by E3.4
The census's 24 `no weapon row` rules change the ability of an attack the sheet holds no weapon row for: natural
attacks a character gains (Dragon Bite, Shifter Claw, Prehensile Hair, the animal-lord bites, Gore, Rock Throwing,
Sleep Spittle, Incorporeal Traits), kinetic blasts (KB Selector, Dark Studies, Emotional Intensity), bombs and
splash weapons (Bomb, Blackstar Bomb, Throw Anything), Mind Blade Finesse and Focused Offense, Hand of the Acolyte.
Give each attack a weapon row (its attack and damage engine rows) where a player character can hold it, with the
census rule applied; name, by mechanism and count, any the input cannot reach.
**Acceptance:** the census reads 0 `no weapon row` rows, or each remaining one names its mechanism and count.

### E3.14 — a thrown weapon's second line (opus; cargo 1; hub) — found by E3.6
The difference table's `thrown-weapon-line` rows (`artifacts/epic_1/e1.7/mechanisms.tsv`; 207 rows at E3.6:
`awk -F'\t' '$5=="thrown-weapon-line"' artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`): PCGen prints a
second line for a melee weapon that can be thrown (`Dagger (Thrown)`: its attack with Dexterity, each iterative attack,
damage, critical, range) and prints the melee line's range as 0. Give a thrown-capable weapon in hand its thrown line's
engine rows (attack, iterative, damage total, threat, range increment and bands) beside the melee rows, and the
comparison's view a weapon key for it. The damage total is computed in `character_hub.rs` (`weapon_damage_total_row`'s
caller), so the card holds `hub`. E3.6's range row reads the record's increment (a dagger's 10) on the melee line; the
three `weapon.<dagger|stake_wood>.range 0 / 10` rows are this mechanism's.
**Acceptance:** no `thrown-weapon-line` row in either committed difference list; `difference-count.txt` lowered by
the rows removed; the two comparison tests pass.

**Added by the lead, 2026-12-05 (D-29):** the damage-ability census row Hand of the Acolyte (a Magic-domain cleric
throws the melee weapon in hand, Wisdom to hit) is this card's: with the thrown line built, the census prints 0
`no weapon row` rows (E3.13 left 1 of 68).

### E3.15 — two weapons in hand: the attack of each (opus; cargo 1; hub) — found by E3.6
The table's one `firearm-attack` row (`gunslinger weapon.pistol.attack.0 4 9`) has no firearm term in it (E3.6
receipt): Codex's 9 is base +5, Dexterity +4, size +1, the `+1`, -2 not sized for its wielder
(`combat.weapon_attack_bonus.pistol`); PCGen holds a second pistol in the Secondary Hand, and its 4 (and the off
hand's 0) fit base + Dexterity + enhancement less the two-weapon penalty (-6 / -10). Find PCGen's terms (the size
term and the mis-size penalty included), give a character holding two weapons the two-weapon attack of each in the
rows the comparison reads (the hub's `two_weapon_*_hand` rows are melee only today), and close the row.
**Acceptance:** the `firearm-attack` row leaves both lists, or a `ruled` row names the rule difference; the two
comparison tests pass.

### E3.16 — a bow's Strength penalty and a composite bow's -2 attack (opus; cargo 1; hub) — found by E3.12
E3.12 applies a composite bow's Strength to its damage (`MIN(%CHOICE,STR)`, the copy's `EQMOD BOWSTR|n`). Two terms of
the same rules are not applied: the rating's attack half (`BONUS:WEAPON|TOHIT|-2|PREVARGT:%CHOICE,STR`: -2 to hit
when the wielder's Strength modifier is under the rating, CRB p.147), and the Strength penalty a plain (non-composite)
bow or sling applies to damage (CRB Chapter 8, Strength Bonus). The attack rows are built without the copy's facts
(`pilot_compute_corpus::carried_weapon_combat_rows`, the hub's in-hand rows), so the rating must reach them through
`character_hub.rs` as it reaches `damage_total` (`copy_facts`, `damage_total::composite_bow_rating`).
**Acceptance:** a composite longbow (+4) held by a character of Strength +2 reads -2 on its attack row, named; a
longbow held by a character of Strength -1 reads -1 on its damage total; the census's `Composite Bow Strength Rating`
row names the attack half's rule.

### E3.10 — the two slow tests that count a weapon's engine rows follow the iterative attack rows (opus; cargo 1; hub) — found by E0.MC
The slow tier at `1016d2cd77` (`artifacts/epic_0/e0.mc/verify_slow.log`; desktop 267 of 269): two listed tests are red.
`character_hub::tests::load_saved_character_carries_every_explanation_detail_verbatim` reads 59 explanation rows where
it pins 57; `print::blocks::print_pf_blocks::print_pf_blocks_weapons_print_as_one_table` reads 10 rows whose id starts
`combat.weapon_` where it pins four per weapon in hand (8). E3.3's iterative attack rows (`1187538a91`) carry that id
prefix; that the two extra rows are those is inferred from the prefix and the count, not bisected. Decide per test
whether the pin moves or the row id does, RED first on `python3 scripts/slow_tier.py run desktop` (or the two names with
`--ignored --exact`). A slow test is skipped by a plain `cargo test`: every later gear card that adds a
`combat.weapon_` row runs these two names.
**Acceptance:** `python3 scripts/slow_tier.py run desktop` → `slow tier desktop: N of N listed tests passed`.

### E3.17 — a firearm's misfire the pinned data states as `FUMBLERANGE` (opus; cargo 1; the `data` token) — found by E3.MC
E3.6 reads a firearm's misfire from its `SPROP` ("Misfire …") and names 5 `Firearm` records as "no Misfire in the PCGen
record". 4 of the 5 state it as `FUMBLERANGE` (Inner Sea World Guide pistol `1`, pepperbox `1-2`, musket `1-2`, cannon
`1`; `iswg_equip_arms_armor.lst:25`–`28` of the pinned data), the token the oracle's sheet prints as
`FIREARM.n.MISFIRE` (`scripts/oracle_harness/sheet-totals.txt.ftl:108`). The converter files `FUMBLERANGE` as metadata
(`convert.rs:2051`), so the tab and the printed sheet read `Misfire —` for the committed Swashbuckler/Gunslinger
build's Pistol (`artifacts/epic_3/E3.MC_cycle_receipt.md`). Read `FUMBLERANGE` on a `Firearm` record as its misfire
where no `SPROP` states one (`convert.rs` `firearm_misfire`, `scripts/firearm_lines_from_oracle.py`); apply to the
records in place by the script from a map file, with the licence step. Count every `Firearm` line of the pinned data
that holds `FUMBLERANGE` (9 files hold the token; E3.MC read 1), with the command.
**Acceptance:** `python3 scripts/firearm_lines_from_oracle.py check <map>` names no record whose pinned line states
`FUMBLERANGE`; the converter's `--check` passes; the print test of the Swashbuckler/Gunslinger build reads
`Misfire 1 · Capacity 1` under the Pistol.

### E3.18 — the slow carried-item test follows a carried weapon's thrown line (opus; cargo 1; hub) — found by E3.MC
`character_hub::tests::worn_vs_carried_a_carried_item_moves_no_number_on_the_sheet` (slow tier, desktop) is red since
E3.14: `Dagger in the pack moved a number`. The one row that differs is `combat.weapon_damage_total.daggerthrown`
(`artifacts/epic_3/e3.mc/slow_carried_dagger_diff.txt`). The helper `worn_vs_carried_sheet_less_the_pack` sets aside a
carried weapon's damage total by the id built from its own key; the thrown line's total has another id. Decide which is
wrong and fix that one: the helper (the thrown total is the carried weapon's own row, like its melee total), or the hub
(the thrown line of a weapon in the pack is filed as an in-hand row). The row's text says "the equipped Dagger
(Thrown)" for a dagger in the pack; make it say what is true.
**Acceptance:** `python3 scripts/slow_tier.py run desktop` → every listed test passes; a test holds a dagger in the
pack and reads its thrown row as a carried weapon's.

### E3.MC — merge check for Epic 3 (fable; cargo all)
**Acceptance:** G-E3; DoD rows 5 and 6.

## Epic 4 — the import

**MOVED TO STC-47 by the operator, 2026-12-05 (`decisions.md §15`): all 28 cards; none is on the board. The text is kept for STC-47, with the scout plans of `artifacts/epic_4/scout/`.**

### E4.1 — class spell lists from every book (opus; cargo 1)
From E0.6: every class's spell list becomes complete across the books we hold. Skald reads the Bard list plus the
later books (`unmet_skald_known_spell_conditions`, `class_bard_skald.rs:1966`, reads `bard_spell_level` only).
The lists are data under `data/rules_tables/`, filled by script from the pinned data, with the licence step.
**Acceptance:** E0.6's census prints 0 `absent` rows for books we hold; the six Olaf spells are accepted.

### E4.2 — every class mix (opus; cargo 1)
From E0.7: each rejection reason is cleared for every class and level. *"There is no such thing as an
unsupported mix"* (operator).
**Acceptance:** E0.7's census prints 0 rejections; `is_supported_multiclass_mix` has no caller that refuses, or
is removed.

### E4.3 — the worn-items refusal (opus; cargo 1)
`worn_items_this_path_cannot_read` (`feat_pillar_and_pool_aggregation.rs:3234-3249`) reaches the user only
together with another refusal (`pf1_adapter.rs:813-821`). Prove that with a test; then make the headless
diagnostics that the corpus path supersedes not reach the user at all.
**Acceptance:** an import with worn magic items and one other refusal lists the other refusal and no
"this path holds no numbers" line.

### E4.4 — the import leaves out what the engine refuses, and lists it (fable; cargo 1; hub)
D-1. `import_pcg_json` (`character_hub.rs:8819-8851`) removes the character folder unless the result is `Saved`
(`:8847`). New: when `resolve_unified_pilot_snapshot` returns claim-blocking diagnostics, the import removes the
named element (a spell, an item, a feat, a class feature pick) from the request, records it, and tries again,
until the character computes. A class level is never removed: a class the engine cannot compute is E4.2's
defect. The record becomes an `## Import Errors` section in `bio.notes` (beside `notes_block`, `map.rs:1048`),
one line per thing: what, why, in plain words. `LoadCharacterScreen.tsx:424` shows "Imported with N errors" and
opens the sheet.
**Acceptance:** the committed Skald/Shifter fixture with one invented spell imports, saves, and the notes hold
one line for that spell; a file PCGen itself loads never ends in `Import failed` across the committed set and
`CODEX_SAMPLE_DIR`.
Symbols: `import_pcg_json`, `import_character_from_json`, `resolve_unified_pilot_snapshot`, `blockedMessageFromDiagnostics`.

### E4.5 — the report prompt (opus; cargo 1)
After an import with errors, one prompt shows the exact text to send and asks. Yes calls `send_report`
(`report_api.rs:151`; `routeReport`, `feedback/reportRoute.ts:29`). The body holds the error lines and the app
and PCGen versions; never the character's name, biography, notes or the file (D-6). The body stays under
`MAX_BODY_BYTES`: a longer list is cut with "and N more". Each outcome (`Sent`, `Unavailable`, `Rejected`,
`NoNetwork`, `TimedOut`) is shown as what it is; a build with no key says reports are not available.
**Acceptance:** a test builds the body for 500 errors and it is under 8,192 bytes; a test proves the name and
notes are absent; a UI smoke row declines and nothing is sent.

### E4.6 — languages, biography and notes in their own fields (opus; cargo 1)
`BioWire` (`wire.rs:119-131`) gains `languages` and `biography`; `map.rs` `MAPPING` (`:73`, `:84-106`) and
`close_biography` (`:1470-1483`) stop making the "Languages" and "Biography" custom feats; `CharacterBioDto`
(`character_hub.rs:7889-7918`) already has the fields. Every `custom-wrong` row of E0.8 is fixed here.
**Acceptance:** E0.8's census prints 0 `custom-wrong` rows; an import test reads the languages on the sheet.

### E4.7 — wrong record names (opus; cargo 1)
From E0.9 list (a): fix each row's `name` in place by script from a map file (the two known: every potion whose
name is "Potion"; `Darkwood Buckler` named "Light Wooden Shield (Base)").
**Acceptance:** E0.9 list (a) prints 0 rows; the imported potions read "Potion of Cure Moderate Wounds" x2 and
"Potion of Cure Light Wounds" x4.

### E4.8 — item matching (opus; cargo 1)
From E0.9 list (b): every `.pcg` item that is in our data under another name form matches
(`catalog.rs:200` `equipment_key`, `:46` `fold`; `map.rs:852-890` `read_item`): PCGen's `Name (Variant)` forms,
customised items by their base and their added properties.
**Acceptance:** list (b) prints 0 rows of kind `in our data, not matched`.

### E4.9 — a player's own item keeps its numbers (opus; cargo 1)
`custom_item` (`map.rs:1126-1140`) writes text only. An item PCGen holds that our data lacks, or that the player
made, keeps its armour bonus, check penalty, weight, damage and slot as custom bonus rows the engine reads
(`character_custom.rs:581-597`), and is listed under "Import Errors" as "not in our books: kept as your own item".
**Acceptance:** an invented armour with +3 armour bonus imports and the Defense tab's "AC by source" has its row.

### E4.10 — the path for a new Pathfinder book (fable; cargo 1)
The pipeline cannot take a book today (`decisions.md §14`). Build the smallest path: an inventory producer for
books outside the frozen `docs/work-inventory.json` (the Starfinder producer is the model); the closure reads
book folders from one table, not `EXTRA_BOOK_DIRS` plus hand lists; a Player Companion row in
`docs/governance/license-matrix.md` and a §4 override in `docs/governance/ogl-pi-blacklist.md`. Write the list
of files a new book changes (`technical-design.md §4.3`) as a checker, `scripts/book_onboarding_check.py`.
**Acceptance:** `python3 scripts/book_onboarding_check.py <book>` (*new*, with a test) prints, for a book not yet
in, every pinned place it is missing from and exits 1.

### E4.11 — Adventurer's Armory 2 and Melee Tactics Toolbox (opus; cargo 1)
Bring both in through E4.10's path, with the licence step and the 5th audit, and any other book E1.4 says a test
character needs. AA2's third-party line: D-9.
**Acceptance:** `python3 scripts/book_onboarding_check.py` exits 0 for each; the Spider-silk Bodysuit and the
Estoc import as catalog items and the bodysuit's armour bonus is in the AC; every pinned count the book moves is
updated with its command.

### E4.12 — Drizzt is a starter character (opus; cargo 1; hub)
Import E1.5's file. What does not come through is added with the Custom tab and the overrides, each with its
note. Add a `StarterSeed` (`starter_seeds()`, `character_hub.rs:2661`); a seed that does not compute is refused
(`:2884-2886`). Write the exception in `docs/governance/ogl-pi-blacklist.md`: one name, by the operator's ruling
of 2026-12-03, no copied text, not a precedent.
**Acceptance:** `restore_starter_characters` restores him; the receipt lists each custom entry and override with
its note; the comparison for his file has 0 differences outside those entries.

### E4.13 — clear the difference table (opus; cargo 1)
The population is `artifacts/epic_1/difference-table.tsv`. E1.7 added one card per mechanism (E4.13a, b, …).
This card is `complete` when every one of those is, and the committed number in `difference-count.txt` is 0.
Known mechanisms at authoring: the armour bonus of an unresolved item (E4.9, E4.11), names (E4.7), damage
ability (E3.4), critical range (E3.5), iterative attacks (E3.3), the range increment (E3.6, closed), the thrown line
(E3.14), the gunslinger's pistol attack (E3.15; E3.6 found no firearm term in it).
**Acceptance:** `cat tests/fixtures/pcg_characters/difference-count.txt` → `0`; the two comparison tests pass.

### E4.13a — the comparison reads the engine rows it skips (opus; cargo 1) — found by E1.7
The comparison's view (`codex_view`, `pcg_import_parity_desktop.rs`) reads a fixed list of engine rows. Read also: a special ability's row (`class_feature.*`, `race.*`, `multiclass.*`), the casting rows E8.7 and E8.8 added (`class_spell.<class>.total_spells_per_day`, `total_extracts_per_day`, `spell_save_dc`, `spells_known`, `class_chassis.<class>.caster_level`), the race's senses row, E3.3's `combat.weapon_iterative_attack.<weapon>.<n>`, a damage reduction row. Key PCGen's `Knowledge (Untrained)` line and a dodge bonus the way Codex holds them; skip a feat line with no name. A row then read that differs is a new named row of the list, not a pass.
**Population:** the 656 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13a"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13b — a skill's parts are engine rows (opus; cargo 1) — found by E1.7
PCGen exports each skill's ranks, ability modifier, misc bonus and armour-check flag; the engine emits `skill.total.<skill>` only. Emit the parts as explanation rows (the ranks are in `skill_allocations` today) and read them in the comparison.
**Population:** the 4268 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13b"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13c — the parts of the totals are engine rows (opus; cargo 1) — found by E1.7
`ac.base`, `ac.dodge`, the misc part of each save, of the melee and ranged attack and of initiative, the character level and the spell resistance are engine rows the comparison reads.
**Population:** the 638 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13c"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13d — armour and shield lines, the check penalty and the speed in armour (opus; cargo 1) — found by E1.7
The worn armour's and shield's lines (total AC, check penalty, max Dex, spell failure) and the character's own three are engine rows. The check penalty the skills take equals PCGen's `ACCHECK` for mithral, darkwood, masterwork and buckler items (16 builds differ by a constant). Armour and load slow the walk speed (10 builds).
**Population:** the 658 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13d"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13e — weights and the load (opus; cargo 1) — found by E1.7
The carried weight, the load band and the three limits are engine rows; the import comparison reads a gear line's weight on the Codex side (today it reads none, so every line differs).
**Population:** the 1305 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13e"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13f — a weapon row names the item (opus; cargo 1) — found by E1.7
Codex's weapon rows name the base weapon; PCGen's line names the item (`Cold Iron Dagger`, `Keen Rapier`). The row names the item the character holds, so the two match, and the base damage, category and multiplier are rows. The druid build's hand conflict (PCGen prints N/A) is fixed in the build; the one unattributed attack row is attributed first.
**Population:** the 686 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13f"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13g — special abilities and granted feats the sheet lacks (opus; cargo 1) — found by E1.7
PCGen lists a special ability no engine row names, a proficiency or bonus feat a class grants, and damage reduction from armour; the import lists feats under another name. Attribute by name form first (a mismatch reads as absent), then emit a row per ability the character has.
**Population:** the 488 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13g"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13h — casting numbers with no engine row (opus; cargo 1) — found by E1.7
Spells per day for the spontaneous casters, the save DC per level, spells known, concentration, and a chosen spell's own caster level, DC and uses are engine rows; the import holds the class spells PCGen holds (a wizard's cantrips, an inquisitor's detect spells).
**Population:** the 360 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13h"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13i — races: Tiefling, Aasimar, darkvision, spell-like abilities (opus; cargo 1) — found by E1.7
PCGen's export of the four Tiefling and Aasimar builds shows no racial ability modifiers or skill bonuses, and Codex applies them: find which side is wrong (the build's book set, or our record) and fix that side. Darkvision for the non-core races and the racial spell-like abilities are engine rows, and the import holds them.
**Population:** the 178 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13i"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13j — worn items the totals miss (opus; cargo 1) — found by E1.7
A worn item's skill bonus (Bracers of Falcon's Aim, 19 builds), natural armour stacking, an item's granted skill ranks, and the AC misc, Dexterity and CMD rows whose cause E1.7 did not establish: attribute each first, then fix.
**Population:** the 76 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13j"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13k — class numbers (opus; cargo 1) — found by E1.7
Multiclass base saves, the Unchained Monk's base attack and Will, the antipaladin's Charisma to saves, Uncanny Dodge in flat-footed AC, Fast Movement, the dragon disciple's ability boost, Psionic Body's hit points.
**Population:** the 49 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13k"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13l — the two refused files (opus; cargo 1) — found by E1.7
`pf_goldielocks` (a monster) and `sf_mechanic_drone` (a companion) are refused, so every exported value differs. After E4.4 the import leaves out what the engine refuses and lists it; what remains needs the operator's ruling (drop the two files from the set, or a `ruled` row), put in `progress.md ## Operator questions`.
**Population:** the 441 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13l"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13m — starfinder names, bulk and credits (opus; cargo 1) — found by E1.7
Class features, racial traits and theme benefits compare by the name with its choice on both sides; the mechanic's bulk and credits spent agree.
**Population:** the 30 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13m"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.13n — the operator's rulings on the rule differences (opus; cargo 1) — found by E1.7
Seven `codex-rule` rules, three `oracle-departs` rules and one trait number were put to the operator by E1.7 (`progress.md ## Operator questions`, Q-E1.7-1 to Q-E1.7-11). Apply each reply: a `ruled` row in `explained.tsv` / `explained_desktop.tsv` naming the reply's section, or the fix the reply asks for. No reply, no row: the difference stands and this card is `blocked-escalated`.
**Population:** the 112 rows of `artifacts/epic_1/difference-table.tsv` whose mechanism names this card in `artifacts/epic_1/e1.7/mechanisms.tsv` (`awk -F'\t' 'NR==FNR{c[$1]=$2;next} c[$5]=="E4.13n"' artifacts/epic_1/e1.7/mechanisms.tsv artifacts/epic_1/difference-table.tsv | awk 'END{print NR}'`).
**Acceptance:** no row of either committed difference list is one of those rows, or each that remains is covered by a `ruled` row; `difference-count.txt` is lowered by the rows removed; the two comparison tests pass.

### E4.MC — merge check for Epic 4 (fable; cargo all)
**Acceptance:** G-E4; DoD rows 7 to 12.

## Epic 5 — one editor

### E5.1 — the editor and its round trip (opus; no cargo)
Add `@mdxeditor/editor` (a named dependency the operator asked for). One component, `apps/desktop/src/editor/`,
with the same props as `MarkdownEditor.tsx`. First test: the byte round trip of `roundTrip.ts` over
`editor/fixtures/` — a file opened and saved with no edit is byte-identical. If MDXEditor rewrites a fixture,
the card finds the setting that stops it or names the shape, and the lead puts the choice to the operator.
**Acceptance:** the round-trip test passes for every fixture, or the receipt lists each shape that changes.

### E5.2 — wikilinks, image drop, autosave, the limit (opus; no cargo)
Carry `wikilinks.ts`, `imageDrop.ts`, `autosave.ts` and the `MAX_EDITABLE_BYTES` read-only rule into the new
component. Their seven test files keep what they assert.
**Acceptance:** the seven tests pass against the new component; tests before = tests after.

### E5.3 — the campaign tabs use it (opus; no cargo)
`AdventureLogTab.tsx:122`, `PartyResourcesTab.tsx:59`, `WikiTab.tsx:266`, `MapsTab.tsx:341`.
**Acceptance:** the UI smoke rows of the four tabs pass; a new row types in the Wiki tab, saves, reopens.

### E5.4 — the text boxes use it (opus; no cargo; sheet)
The field list of `decisions.md §8`: Biography and Notes (`CharacterSheet.tsx:627` `FreeTextTab`), the campaign
description (`CreateCampaignScreen.tsx:144`, `EditCampaignScreen.tsx:208`), the custom record description and
rest text (`CustomDialog.tsx:136`, `:176`), the item description (`CreateItemDialog.tsx:69`), the DM toolkit
notes (`DmToolkitScreen.tsx:422`, `:430`). Not the bug report form (D-8). The stored value stays Markdown text
in the same field.
**Acceptance:** `grep -rIl '<textarea' apps/desktop/src --include=*.tsx | grep -v '\.test\.'` lists `App.tsx`
only; a UI smoke row writes a heading and a list in Notes and reads them back.

### E5.5 — CodeMirror leaves (opus; no cargo)
Delete `MarkdownEditor.tsx`, `Toolbar.tsx`, `livePreview.ts`, `readingView.ts` and what only they use; remove
`@codemirror/*`, `@lezer/*`, `marked` from `apps/desktop/package.json` and the lock file.
**Acceptance:** `grep -rlE "from ['\"](@codemirror|@lezer|marked)" apps/desktop/src | awk 'END{print NR}'` → 0;
`npm run typecheck && npm test` pass; the bundle size before and after is in the receipt with its command.

### E5.6 — the printed sheet renders Markdown (opus; cargo 1)
Biography and notes print as raw lines (`print/blocks/core.rs:60-62`, `notes.rs:9`, `bio_notes.rs:33`). Convert
headings, bold, italic, lists and links to Typst content (Typst `=0.15.1`); anything else prints as plain text.
Never pass user text to Typst as code.
**Acceptance:** a print test: `**bold**` prints bold with no asterisks; a line `#import "x"` prints as those
characters; the "Import Errors" section prints as a list.

### E5.7 — the Custom record description and the GM's rest text print their Markdown (opus; cargo 1) — found by E5.6
E5.4 made the Custom record's description and the GM's rest and recovery text Markdown boxes (`CustomDialog.tsx:136`,
`:176`); the sheet still prints them as raw lines: `print/blocks/extras.rs` `record_row` (`record.description.split('\n')`
into `notes`, the `custom` look) and `print/blocks/rest.rs` (the override text). E5.6's reader is
`print/blocks/markdown.rs` (`SheetRow::with_markdown`); the `bio`, `notes` and `table` looks print a row's `markdown`
through `bio.typ`'s `markdown` function. Give the two blocks' Markdown rows to the same reader and their looks the same
function.
**Acceptance:** a print test: a Custom record description `**bold**` prints bold with no asterisks and `- a` prints as a
list item; a rest override `## Short rest` prints without its `##`.

### E5.MC — merge check for Epic 5 (fable; cargo all)
**Acceptance:** G-E5; DoD row 13.

## Epic 6 — Starfinder and Cyberpunk RED

### E6.1 — the Starfinder choice census (opus; cargo 1)
A test that lists every choice a Starfinder class, theme, race or archetype gives at each level, and for each:
can the player pick it on the sheet, change it, and is its gate and count enforced. Known gaps at authoring
(`intake.md` 2c; confirmed at `sf_level_up.rs:331-342`, `sf_choices.rs:362-364`, `sf_creation.rs:407-423`,
`:465`, `:533-536`). Output: `artifacts/epic_6/sf-choice-census.tsv`.
**Acceptance:** the test prints a count per verdict; each gap names a card of E6.2 to E6.5 or a discovered one.

### E6.2 — the ability code takes a game system (fable; cargo 1)
`abilities.rs` is Pathfinder-only (`package()` `:162-163`, helpers `:59-129`) and `ability_budget` builds on
`compute_pilot_base_chassis`. Give it a game-system parameter and the Starfinder base and facts. No Pathfinder
number moves.
**Acceptance:** every Pathfinder ability test passes unchanged; a Starfinder character's budget is read through
the same command.

### E6.3 — the Starfinder Abilities tab (opus; no cargo)
`StarfinderCharacterSheet.tsx` has a button row (`:80-93`), no tab bar. Mount the existing `AbilitiesTab`
(`AbilitiesTab.tsx`, `AbilitySubTab.tsx`) with the Starfinder sub-tabs the census names.
**Acceptance:** a UI smoke row opens the tab on a Starfinder character and picks one ability.

### E6.4 — Starfinder picks can be made and changed, with gates and counts (opus; cargo 1)
Every census row "cannot pick" or "cannot change" (exploits, drone mods, and the rest) is fixed; gates and
counts are enforced in the backend; the count add has the Pathfinder shape (D-10).
**Acceptance:** the census prints 0 rows of those two verdicts.
**Closed by the operator, 2026-12-05 (`decisions.md §15`):** stopped at `6896a61271` with 17 rows of this card open; they are `../stc-47-intake.md` item 10.

### E6.5 — Starfinder skill ranks (opus; cargo 1) — MOVED TO STC-47 by the operator, 2026-12-05; not on the board
Ranks are policed at the current level's maximum in the backend, and editable on the sheet.
**Acceptance:** a test refuses one rank too many; the census row for skill ranks is `ok`.

### E6.6 — the Cyberpunk RED choice census (opus; cargo 1) — DEFERRED by the operator, 2026-12-04; not on the board; `forward-scope-register.md` P-7
The same census for roles, role abilities and their sub-choices, cyberware, the deck, housing. Known gaps:
`save_role_choices` (`cpr_creation.rs:1353`) is saved and never loaded outside tests, nor printed;
`CprPurchase` (`cpr_improve.rs:77-94`) has no sub-choice; cyberware installs only; the deck screen computes and
does not save; housing is read (`cpr/sheet.rs:714-724`) and never set. Lifepath and STATs are creation facts
(D-11). Output: `artifacts/epic_6/cpr-choice-census.tsv`.
**Acceptance:** a count per verdict; each gap names a card.

### E6.7 — role sub-choices are loaded, printed and asked for (opus; cargo 1) — DEFERRED by the operator, 2026-12-04; not on the board; `forward-scope-register.md` P-7
**Acceptance:** a saved sub-choice shows on the sheet and in `cpr_sheet_print.rs`; raising a Rank that gives a
choice asks for it.

### E6.8 — cyberware can be removed (opus; cargo 1) — DEFERRED by the operator, 2026-12-04; not on the board; `forward-scope-register.md` P-7
**Acceptance:** remove restores the Humanity rule the book states, with its explanation row; a test for each
direction.

### E6.9 — the deck and housing are saved (opus; cargo 1) — DEFERRED by the operator, 2026-12-04; not on the board; `forward-scope-register.md` P-7
**Acceptance:** a deck built on `CyberpunkDeckScreen.tsx` is on the saved character after a reload; housing can
be set and the sheet reads it.

### E6.10 — the Starfinder rule package is what the converter writes (opus; cargo 1; a `data` card) — found by E3.MC attempt 2
E6.4's attempt 6 (`6896a61271`) wrote two files of the Starfinder rule package from a map file
(`artifacts/epic_6/e6.4/r15/data_fix_map.tsv`, 2 rows): `data/starfinder-1e/sheet_rules/_pool_members.json` (the
Bellflower Training Feat pool lists its seven feats) and `data/starfinder-1e/sheet_rules/_vars/v16b355a43c428daa.json`
(the Cache Capacitor variable reads the technomancer's level). The converter does not write those bytes, so the gate
stage `sf-sheet-rules-check` is red at `7eed21f1a8`: `stale on disk: _pool_members.json`,
`stale on disk: _vars/v16b355a43c428daa.json`, `verdict=FAIL problems=2`
(`artifacts/epic_3/e3.mc/r13/gate_detail.log`). The stage is not in `verify.sh --quick`, the set a data card runs.
Make the converter write what the two rows state (the place the two facts live is the converter or the input it reads,
not the package file), or state in the receipt why a row cannot be converted and what the package then holds. The two
picks E6.4 made must still be offered. Second half, because this is the second event of the retro key
`data-card-skips-corpus-sweep-and-rule-package-check` (E8.5, then E6.4): a card that changes a file under `data/` runs
`sheet-rules-check`, `sf-sheet-rules-check` and `corpus-sweep` before it returns, by a mechanism (the quick set when a
file under `data/` differs from `origin/develop`, or the `DATA_CARDS` verify step), not by a sentence in a prompt; or
the receipt says plainly that the lead chose not to build it.
**Acceptance:** `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check` prints
`verdict=PASS`; `bash scripts/verify.sh --local --only sf-sheet-rules-check --only sheet-rules-check --only corpus-sweep`
passes its 3 stages; E6.4's tests of the two picks pass by name; the Starfinder choice census
(`artifacts/epic_6/sf-choice-census.tsv`) prints no more `cannot pick` or `cannot change` rows than the 27 of
`../stc-47-intake.md` item 10.

### E6.MC — merge check for Epic 6 (fable; cargo all)
**Acceptance:** G-E6; DoD row 14 (Starfinder only since 2026-12-04). Amended 2026-12-05: no more than the 27 named rows (`decisions.md §15`).

## Epic 8 — spells

### E8.1 — what the spell surfaces show today (opus; cargo 1)
A census, as a test: for every spellcasting class we hold, its kind (`spellbook`: has the add and the copy way, with the per-level number the class gives; `knows`;
`prepares from the list`; `other`: extracts, psionics), each with the book line that says so, and for each of the tab (`spellsTabModel.ts`), the per-day model
(`spellsPerDayModel.ts`), the add-spell window (`spellDialogModel.ts`) and the print blocks
(`print/blocks/spells.rs:93` `spells`, `:199` `spellbook`): what it shows of `decisions.md §11a`'s list. A
second list: every spell record and whether it holds component codes and a school; every equipment record that
lets its user cast a spell, with the spell and the uses per day, or `not stated in the data`. Output:
`artifacts/epic_8/spell-surface-census.tsv`, `spell-fields.tsv`, `item-spells.tsv`.
**Acceptance:** a count per class kind; a count of spell records without component codes; a count of item-spell
records; each gap names a card of E8.2 to E8.6 or a discovered one.

### E8.2 — the add-spell window filters (opus; no cargo)
Filters for spell level, school, and domain (for a class that has domains). The filter values come from the
spell records, not a list in TypeScript.
**Acceptance:** `spellDialogModel.test.ts`: level 2 + Evocation lists only those; a UI smoke row sets both
filters and reads the first row.
Symbols: `spellDialogModel`, `resolveAddSpellAffordance`.

### E8.3 — the Spells tab: a section per level, component codes (opus; no cargo; sheet)
One section per spell level (0, 1, 2, …), each with its heading and, for a caster who knows spells, "known N of
M". Each spell shows its component codes (V, S, M, F, DF and the rest the data holds). No arcane or divine
grouping (D-17). Every spell record without codes (E8.1) gets them from the pinned data by script, with the
licence step.
**Acceptance:** `spellsTabModel.test.ts`; E8.1's count of spell records without component codes is 0, or each is
named with its PCGen line; a UI smoke row reads a level heading and one spell's codes.

### E8.4 — spellbook casters: two buttons, per-day numbers, a spell not yet castable (opus; cargo 1)
For every class E8.1 calls `spellbook`: two actions on the Spells tab, "Add to spellbook" (shows "N of M
left at this level") and "Copy from a spellbook" (no count). Each spell row shows its way in.
The Spells tab states, for each spell level, how many spells the character may cast each day (the engine's
`total_spells_per_day` rows; `per_day_id`, `print/blocks/spells.rs:64`). A spell in the spellbook of a level the
character cannot cast yet is shown and marked "not castable yet". No screen for choosing the day's spells is
added; if one exists, the census of E8.1 names it and the operator rules on it.
**Acceptance:** a wizard test: the tab model holds a per-day number for every castable level; a copied level-5
spell on a level-3 wizard is in the spellbook and marked; a UI smoke row uses each button once; the same test
for one other `spellbook` class of E8.1.

### E8.5 — item spells (opus; cargo 1)
From E8.1's `item-spells.tsv`: an item the character wears or holds that gives a spell adds a row to an Items
section of the Spells tab: the item, the spell, the uses per day. The row is an engine explanation row. An item
whose data does not state the uses is listed in the receipt with its PCGen line and fixed in the data by script.
**Acceptance:** a test equips one such item and reads its row; unequipping removes it; the receipt names the
count of item-spell records that state their uses, out of the census total.

### E8.6 — the printed spell page (opus; cargo 1)
`print/blocks/spells.rs`: per spell level, the number per day and that many tick boxes (D-19); for a caster who
knows spells, the number known; each spell with its component codes; a part "Spells from items" with each item's
rule and one tick box per daily use. Print the rule; the page does not track use.
**Acceptance:** `print_pf_blocks` tests for a wizard, a sorcerer and a character with an item spell; the lead
reads the three printed pages and quotes the level-1 line of each.

### E8.7 — casting rows the surfaces miss for five held casters (opus; cargo 1) — discovered by E8.1
The census class rows naming E8.7 (`awk -F'\t' '$1=="class" && $9=="E8.7"' artifacts/epic_8/spell-surface-census.tsv`):
Bard and Skald emit no per-day row the surfaces read at level 20 (Bard no spells-known row either), though they do at
1, 4 and 10; Bloodrager's per-day rows are `spells_per_day`, a shape `PER_DAY_ID` and `per_day_id` do not read;
Arcanist and Witch carry spellbook-size rows whose per-level number (the wizard's) no line of our data or the
oracle states for them (`borrowed_rule` in `ground_spellbook_size`).
**Acceptance:** the census, re-run (`scripts/spell_surface_census.py --dump-engine` then `--check`), has 0 class rows
naming E8.7; for the two book numbers, the rule line is in the data with its source, or the operator rules the
borrowed rule stands and the census reads that ruling.

### E8.8 — casting rows for the 17 casters the engine emits none for (opus; cargo 1) — discovered by E8.1
The census class rows naming E8.8: at every sampled level (1, 4, 10, 20, from the first CAST row) the engine
emits no per-day, spells-known or spellbook-size row for Inquisitor, Oracle, Summoner, Adept, Antipaladin, the six
Occult Adventures casters, Magus, the vigilante Warlock and Cabalist, and three bestiary racial-caster classes.
No Spells tab, per-day, add-window or print surface can show these classes' casting. Split by book if one card
is too wide; the bestiary classes may be ruled out of the player roster by the operator, with the ruling quoted.
**Acceptance:** 0 class rows naming E8.8 in the re-run census; a test per class reads its per-day rows at its
first casting level.

### E8.10 — psionic powers on the spell surfaces (opus; cargo 1; sheet) — discovered by E8.1 as E8.9; ruled in by the operator
The operator, 2026-12-03, on the lead's default D-21 (which had deferred this): *"Do not defer politics."* The lead
reads "politics" as "psionics" (`decisions.md §12` D-21). So powers belong on the spell surfaces, in this package.
14 classes are psionic (`FACT:SpellType|Psionic`); at E8.1, 8 emit power-point or powers-known rows at a sampled
level and 6 emit none; no spell surface reads either. Do, for all 14: (a) the engine emits, as explanation rows,
the power points per day, the powers known (count, and the highest power level) at every level the class
manifests; (b) the Spells tab shows a psionic class the way `decisions.md §11a` shows a caster who knows spells:
one section per power level, "known N of M", the cap policed in the backend with the Custom tab add; the heading
says Powers, and the per-day line is the power point total, not slots; (c) the add window offers the class's
powers with the level filter (and discipline where the records hold it); (d) the printed spell page prints the
power point total with a blank track to tick off, the number known per level and each power. Print the rule; no
screen spends power points. Every number is an engine row. The census (`scripts/spell_surface_census.py`) names
this card for the psionic rows (it named E8.9; the id changed so that no earlier dispatch note reaches the card).
If the card is too wide for one turn: finish whole classes, return `partial` with each class left by name.
**Acceptance:** the re-run census has 0 class rows naming E8.9 or E8.10; a test per psionic class reads its
power points and powers known at its first manifesting level; one over the known count is refused in the backend;
a UI smoke row opens the Spells tab of a psion and reads a power level heading; a print test reads the power
point line.

### E8.11 — an archetype's granted casting class prints its spell rows (opus; cargo 1) — found by E2.13
E2.13 holds an Investigator with the Psychic Detective archetype to the Psychic Detective known count
(`class_casting_tables::granted_casting_levels`). Two things it left (`artifacts/epic_2/E2.13_cycle_receipt.md`):
`explain_tabled_caster_spell_rows` reads only the character's own class levels, so the sheet prints no per-day or
spells-known row for the granted class; and the template's `BONUS:SPELLCAST` -10 on the Investigator's own extracts is
not applied (nothing reads `SpellCell`), so the extracts are still served. Count the rules in the package that give
levels in a caster class this way, with the command, and cover each.
**Acceptance:** a test reads the Psychic Detective per-day and spells-known rows of an Investigator with the archetype
at levels 1 and 4, as engine explanation rows; the same character has no extract-per-day row, or a `ruled` note with
the oracle line says why it keeps them; the Spells tab model and the printed spell page show the rows.

### E8.12 — the rule package and the corpus sweep follow the item spell lines (opus; cargo 1; the `data` token) — found by E3.MC
E8.5 (`f265c60e74`) wrote `SPELLS:` lines into 49 records under `data/corpus/` and changed
`crates/codex-ingest/src/pcgen_import/ir_converter.rs`. Two gate stages that are not in the quick set went red with it
and are red at `370bfc2e31` (`artifacts/epic_3/E3.MC_cycle_receipt.md`, `artifacts/epic_3/e3.mc/gate_named_tests.log`):
`corpus-sweep` — 17 findings in 17 records, each `token not byte-present in corpus token closure: SPELLS:…` (a line
that carries a redacted name or a `PREDEITY` part is not the pinned line byte for byte); `sheet-rules-check` — 33
problems (32 `stale on disk`, 1 `unexpected file on disk`): `data/sheet_rules/` was not brought in step with the
converter. The slow test `package_on_disk_is_fresh_and_clean` (`crates/codex-ingest/tests/sheet_rule_convert_gate.rs`)
fails on the same 33. Bring the rule package in step in place, by script from a map file, with the licence step; make
the 17 lines pass the sweep (the redaction exemption of `decisions.md §24`, or the line as the pinned data states it).
**Acceptance:** `bash scripts/verify.sh --local --only corpus-sweep --only sheet-rules-check --only slow` (through the
door) → the first two pass and `package_on_disk_is_fresh_and_clean` passes; the 5th audit's two tails.

### E8.13 — the Spells tab's first sentence does not deny the per-day numbers under it (opus; no cargo; sheet) — found by E8.MC
The Spells tab opens with "Save DCs and slot totals are not computed for this build yet." whenever the snapshot
holds no `spellbook` (`CharacterSheet.tsx:1155`; the sentence is older than this package). Since E8.3 and E8.4 the
level headings under it print the engine's per-day rows ("Wizard: 4 per day"), so the sentence is false for every
caster with a per-day row; seen on a Wizard 5 (`artifacts/epic_8/e8.mc/smoke/sheet-spells-level-sections-and-components.png`).
The sentence says only what the tab does not show (a save DC, when no engine row gives one), or goes. No number is
derived in TypeScript.
**Acceptance:** a `spellsTabModel.test.ts` case: with a per-day row the opening text does not say slot totals are
not computed; the smoke row `sheet-spells-level-sections-and-components` forbids that sentence and passes.

### E8.MC — merge check for Epic 8 (fable; cargo all)
**Acceptance:** G-E8; DoD rows 17 and 18.

## Epic 7 — closure

### E7.1 — final acceptance, retrospective, sweep (fable; cargo all; gate)
`workflow-instruction.md §11` steps 1 to 3. It holds `gate`: it writes to `scripts/verify-baselines.env` the six values its final
full run measures (the run's last re-measure; G-E0 row E0.4, found by E0.MC), and quotes a run with no `stale` note for them.
**Acceptance:** G-CL.

### E7.2 — release notes and the pointer (opus; no cargo)
§11 step 4. **Acceptance:** the sentinel is gone; the notes validator passes.

### E7.3 — architecture docs (opus; no cargo)
§11 step 5. **Acceptance:** the truth-up receipt is in `receipts.md §1`; the claims critic found no false line.

### E7.4 — graphify, last (opus; no cargo)
§11 step 6. **Acceptance (amended by `decisions.md` D-32, 2026-12-06):** the graphify gate ran last on a clean tree at `origin/tranche-45`; its receipt is in `receipts.md` and names the SHA the graph really indexes. (Before D-32: "the graphify receipt holds the indexed SHA = `origin/tranche-45`"; a lane tree holds no graph, so that cannot be met from a lane.)

### E7.5 — the PR, the merge, the publish (opus; no cargo)
§11 steps 7 and 8. **Acceptance:** `publish-tester-release.yml` on `develop` is green on three systems.
