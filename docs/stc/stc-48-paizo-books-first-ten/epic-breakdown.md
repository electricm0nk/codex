---
title: STC-48 — epic breakdown
artifact_type: epic-breakdown
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — epic breakdown

## 1. Parallel/serial map (read this first)

| Epic / cycle | Parallel? | Tier | Notes |
|---|---|---|---|
| E0.1 → E0.2 | no | sonnet | Gate. Nothing else starts until both are `Done`. |
| E1.1 → E1.2 → … → E1.10 | **no**, one at a time, in this order | opus | Every book writes the shared files (book table, count pins, `data/sheet_rules/_*`). `decisions.md` D-7. |
| E2.1 | no | opus (read-only) | After E1.10. Fresh agent, no book-card context. |
| E2.2 | no | sonnet | After E2.1 and every card it raised, **and after E6.5**. Runs the full gate. |
| E3.1 | **yes-always** (beside E0.2–E2.2) | opus | Reads the PCGen data, writes one file under `artifacts/epic_3/`. Own worktree. |
| E4.1 → E4.2 | no | opus | After E2.2. Waits on the testers' version; a question stops only these two and E5. |
| E5.1 → E5.2 → … → E5.6 | no | sonnet / opus / haiku | Closure. E5.1 can stop it all. |
| E6.1 | **yes-after-E0.1** (beside E0.2–E1.10) | opus (read-only on the repo) | Gate of E6: counts the form, holds three operator questions. A waiting question stops E6.2–E6.5, then E2.2 and E5; the book cards go on. |
| E6.2 → E6.3 → E6.4 → E6.5 | no within E6; **yes** beside the book cards | opus, opus, opus, sonnet | Pack and print files only (`decisions.md` D-20). Must be `Done` before E2.2. Numbered last, not run last (`decisions.md` D-19). |

**Shared-file partition.** The files every E1 card writes: `crates/codex-ingest/src/pcgen_import/system_books.rs`,
`docs/work-inventory.pathfinder-1e-added.json`, `docs/governance/license-matrix.md`, `data/sheet_rules/_*`, the count-pinning
tests (`technical-design.md §4`), `docs/testing/test-inventory.tsv` and `.md`. E3.1 writes none of them. E4.1 and E4.2 write
`scripts/package_name_guard.py`, `scripts/release/write_release_manifest.py` and the files named in their criteria; no E1 card
does. **No E1 card runs beside another E1 card, and none runs beside E2.2.** The E6 cards write the files of
`decisions.md` D-20; no E1, E3 or E4 card writes them. **One file is shared by E1 and E6:** `docs/testing/test-inventory.tsv`
(and its rendered `.md`). Each side adds its own rows; the push protocol of `workflow-instruction.md §5` (fetch, rebase,
push) settles it, and after such a rebase the card runs `python3 scripts/test_inventory.py render` and `check` again.
**No E6 card runs beside another E6 card, and none runs beside E2.2.**

**Cross-bundle.** STC-47 must be merged first (`decisions.md` D-6). STC-46 is closed and merged; only the E6 cards write
pack files. If any other card's diff touches a pack file, stop and ask (`needs-todd`). STC-49 may run at the same time on
frontend files; if an E6 card needs a file under `apps/desktop/src/`, stop and ask (`decisions.md` D-20).

**Counts.** 7 epics, 28 cards: E0 2, E1 10, E2 2, E3 1, E4 2, E5 6, E6 5 (`awk '/^### E[0-9]+\.[0-9]+/{n++} END{print n}' epic-breakdown.md` → 28).

## 2. The book criterion (B1–B9), used by E1.1–E1.10

A book card is `complete` only when all nine hold for **its** book. `<id>` is the data folder name, `<line>` its PCGen folder.
Commands run from the repo root, inside the card's worktree, through the test door `scripts/run_tests.sh` where it runs tests.

- **B1. Table and inventory.** `<id>` is a row in `BOOK_DIRS` (`crates/codex-ingest/src/pcgen_import/system_books.rs`), in sorted
  order. `python3 scripts/book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json --book <id>` ran, and
  the same command with `--check` exits 0.
- **B2. Registrations.** `python3 scripts/book_onboarding_check.py <id>` exits 0. The checker's list is a **floor**: a red build
  after it passes names one more registration. Fix it in this card, and raise a card (tag `STC-49-intake`) to teach the checker.
- **B3. Data.** Generated with the existing per-kind generators and their enrichers (`technical-design.md §3`), in that order.
  `sheet_rule_convert` runs with `--dump <dir>` into scratch and only this book's files are copied; **never `--write`**.
  Equipment with an armour bonus has its `_settled/equipment.json`. A record under a third-party copyright line is left out and
  listed. No `data/stubs/<id>.json` is added (an operator ruling, never the agent's).
- **B4. License.** `data/corpus/<id>/LICENSE.json` (shape: `docs/governance/ogl-pi-blacklist.md §5`) and a row for the book in
  `docs/governance/license-matrix.md`. Product Identity is redacted by the generators, not by hand.
- **B5. Accounted.** For each of the six kinds, `held_<kind>` and `pcgen_<kind>` for this book (from
  `python3 scripts/book_census.py`) are in the receipt as a table, with the excluded units each named by reason, and held plus
  excluded equals `pcgen_<kind>`. The census counts **files**, not records: the receipt says what the files-versus-records
  difference is for this book, with the command. `python3 scripts/book_census.py --check` exits 0.
- **B6. Reach.** For every kind the book has units of, a test named by what it guards (no package or tranche name) shows a record
  of the book resolving through the catalog the player reads, with its name and description. For a book with equipment that carries an armour bonus, a desktop test also shows one such item with the armour bonus on the AC explanation rows (the shape of STC-47's `the_two_new_books_items_resolve`; E0.1 finding). Each new test file is a row of
  `docs/testing/test-inventory.tsv`, then `python3 scripts/test_inventory.py render` and `check`.
- **B7. Gates.** The card's gate set in `acceptance-and-verification.md §3` passes, each as `bash scripts/verify.sh --only <stage>`. The PCGen difference count does not move in a book card: `git diff --stat origin/tranche-48...HEAD -- tests/fixtures/pcg_characters/difference-count.txt` prints nothing (E0.1 finding).
- **B8. Counts.** Every count the card moved has its old and new value found by `grep` across `tests/`, `src/`, `apps/` and its
  re-derive command in the receipt. The floors in `scripts/verify-baselines.env` are **not** touched here (E2.2).
- **B9. Audits and receipt.** The dual audit (`workflow-instruction.md §6`), the PI audit, and the four-check wired-integration
  audit are clean on the card's diff; the other books' files are unchanged except the named exceptions
  (`git diff --stat origin/tranche-48...HEAD -- data/corpus data/sheet_rules data/rules_tables` read book by book); the receipt is
  written; retro events are logged; the card is `Done`.

## 3. Cards

### E0.1 — Launch preflight (CODEX-16)
**Tier:** sonnet. **Depends on:** the operator's go, STC-47 merged.
- Every command of `workflow-instruction.md §1` prints its expected output; the output is pasted in the receipt.
- The STC-47 merge commit is written to `artifacts/epic_0/stc47-merge-sha.txt`, and `git merge-base --is-ancestor $(cat <that file>) HEAD` exits 0 on `tranche-48`.
- `python3 scripts/book_onboarding_check.py --help` and `python3 scripts/book_inventory_producer.py --help` exit 0.
- The exit-75 rule of `workflow-instruction.md §2.1` is checked against the merged `scripts/verify.sh` and `scripts/run_tests.sh` (`grep -n '75\|slot wait' scripts/verify.sh scripts/run_tests.sh scripts/compile-cache.sh`); if the code, the message or the wait time differ, E0.1 corrects the paragraph and logs a `correction`.
- STC-47's card E4.11 is `complete` (read from the merged `kanban.md` of STC-47), **and** its acceptance commands are re-read; if they differ from `B1`–`B7`, E0.1 writes the difference as a `correction` and raises a card to change this file.
- This card moves itself to `In Progress` and, at the end, to `Done`: that is the first live test that a dispatched agent can write to YouTrack. If it cannot, the receipt says so and `workflow-instruction.md §2.6` fallback applies.
- **Done when:** every row of the receipt's check table is `ok`, or the one that failed is on a `needs-todd` question.

### E0.2 — Count the ten books again (CODEX-17)
**Tier:** sonnet. **Depends on:** E0.1.
- `python3 scripts/book_census.py --output docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv` runs, then the same with `--check`; both exit 0.
- `content-unit-inventory.md` has one row per book and kind with the figure and its command; the file says which figures are measured and which are still estimates.
- Any figure that differs from the intake cards' census figures is a `correction` event and a comment on that book's intake card (CODEX-2…11).
- If a re-count would change which ten books are the largest, report it; the ten stay (`decisions.md` D-3).

### E1.1 — Adventurer's Armory (CODEX-18)
B1–B9 for `adventurers_armory` (`player_companion`). Census figures, estimated: 293 equipment, 4 feats. **Specific:** the `_settled/equipment.json` for armour; the `book_routing` arm in `equipment_gap.rs`.

### E1.2 — Technology Guide (CODEX-19)
B1–B9 for `technology_guide` (`campaign_setting`). Estimated: 215 equipment, 12 feats, 16 spells, 1 class, 42 class features. **Specific:** `CLASS_FAMILY_BOOKS` for the class; the spell registrations.

### E1.3 — Monster Hunter's Handbook (CODEX-20)
B1–B9 for `monster_hunters_handbook`. Estimated: 140 equipment, 37 feats, 9 spells, 64 class features.

### E1.4 — Animal Archive (CODEX-21)
B1–B9 for `animal_archive`. Estimated: 133 equipment, 13 feats, 10 spells, 13 races, 123 class features. **Specific:** `RACE_CORPUS_BOOKS` and `BOOK_SOURCES` for the races.

### E1.5 — Martial Arts Handbook (CODEX-22)
B1–B9 for `martial_arts_handbook`. Estimated: 13 equipment, 67 feats, 214 class features. **Specific:** feat prerequisite tokens.

### E1.6 — Advanced Class Origins (CODEX-23)
B1–B9 for `advanced_class_origins`. Estimated: 37 equipment, 15 feats, 10 spells, 230 class features; 85 `.MOD` rows. **Specific:** B9's other-books check names every held record that moves.

### E1.7 — Occult Origins (CODEX-24)
B1–B9 for `occult_origins`. Estimated: 1 equipment, 13 feats, 18 spells, 217 class features.

### E1.8 — Haunted Heroes Handbook (CODEX-25)
B1–B9 for `haunted_heroes_handbook`. Estimated: 13 equipment, 21 feats, 9 spells, 200 class features.

### E1.9 — Heroes of Golarion (CODEX-26)
B1–B9 for `heroes_of_golarion`. Estimated: 8 equipment, 21 feats, 245 class features; 150 `.MOD` rows. **Specific:** `decisions.md` D-5. No OGL page check. Third-party copyright lines: leave the record out and list it.

### E1.10 — Blood of the Beast (CODEX-27)
B1–B9 for `blood_of_the_beast`. Estimated: 26 feats, 15 spells, 546 class features; 832 `.MOD` rows. **Specific:** the largest risk of the package. Before any data is written, the card lists which held books' records the 832 rows name; B9's other-books check must then match that list exactly.

### E2.1 — Independent check of the ten books (CODEX-28)
**Tier:** opus, read-only. **Depends on:** E1.10.
- A fresh agent re-derives, with its **own** command, `pcgen_<kind>` and `held_<kind>` for each of the ten books and compares them with the receipts.
- It reads 20 records per book, chosen by a seeded random draw (seed in the report), against the PCGen file they came from: name, description, numbers, and Product Identity.
- The report has one section per book and a closing section **"What this proof does not cover"** (AGENTS.md rule 7): at least the kinds the census does not count, `.pcc` includes, and a book's own printed text.
- Each finding is a `correction` event and a card (`Found in E2.1:`), or a note why it is not one. **Done when** the report is in `artifacts/epic_2/` and every card it raised is `Done`.

### E2.2 — Full check and count floors (CODEX-29)
**Tier:** sonnet. **Depends on:** E2.1 and its cards; E6.5.
- `scripts/verify.sh` (full) exits 0 through `scripts/run_tests.sh`; exit code captured on the next line, never piped; the number of suites run is checked, not only the summary line.
- Every `test result: FAILED` line, if there is one, is traced to its `Running` line and a named suite.
- `scripts/verify.sh --full --show-actuals`; the floors in `scripts/verify-baselines.env` that moved up are raised in **one separate commit** with that output in the message. No floor goes down.
- The run happens **after the last write that can move a figure**; the receipt names the SHA it ran at.

### E3.1 — License sort (CODEX-30)
**Tier:** opus. **Depends on:** E0.1. Read-only on the PCGen data.
- `artifacts/epic_3/license-sort.md`: one row per publisher folder in `ls "$PCGEN_REPO_DIR/data/pathfinder" | grep -v paizo` and per game system folder in `ls "$PCGEN_REPO_DIR/data"` (minus the shared and tooling folders, each named), with: where it goes (OGL: this repo, pack model; not OGL: private repo), why, and the PCGen file and line that show it.
- The rules of `decisions.md` D-4 are applied as written: unclear and in PCGen means OGL; only something very obvious makes it not OGL.
- A closing section says whether the rules change `docs/governance/third-party-tier-licensing-survey.md` or the Dreamscarred Press gate, **without changing either**; if they would, a `needs-todd` question.
- The row count is checked: every folder of the two `ls` commands is a row, or is named as left out with a reason, and the two sum to the `ls` counts.

### E4.1 — Retire the old release-notes label (CODEX-31)
**Tier:** opus. **Depends on:** E2.2.
- First step: the testers' version. Read `CODEX-12`'s comments; if there is no operator answer that the testers are on 0.45 or newer, comment and tag `needs-todd`, and stop this card (E4.2 and E5 wait).
- Test first. The release tool stops writing `release_notes_path`; the field leaves the schema; the old string leaves the package-name guard's list; the two "retire in 0.47" lines are gone: `grep -n 'release-notes.md": "retire\|Retire in 0.47 (DEF-5): then' scripts/package_name_guard.py scripts/release/write_release_manifest.py` prints nothing.
- The release-tool tests and `bash scripts/verify.sh --only package-name-guard` pass.

### E4.2 — Retire the other legacy values (CODEX-32)
**Tier:** opus. **Depends on:** E4.1. Same first step as E4.1, with `CODEX-13`.
- Test first. The `tranche_id` value `STC-CODEX-SD-16` leaves the update and channel files; the `codex-tranche-2-5` promotion-evidence id and the GitHub labels `tranche-2.5` and `sd-16-e8` are retired (new labels named by function; closed issues keep the old ones).
- A grep for each retired string across `scripts/`, `.github/`, the release docs folder (not closed packages' prose) finds none in live code; the old files that must keep them for the closed history are named.

### E5.1 — Closure scan (CODEX-33)
**Tier:** sonnet. **Depends on:** E2.2, E3.1, E4.2.
- Every Definition of Done row in `scope-draft.md §4` is checked with its command and its output is in the receipt. Rows 1–9 first; then row 10: every work card `Done`, every `STC-48-intake` card is `Done` with a comment that names its work cards and each of those work cards is `Done`, `project: CODEX tag: needs-todd #Unresolved` empty. Row 11: the retrospective section on the YouTrack process exists (E5.2). Row 13: the commands of `acceptance-and-verification.md §1` row 13.
- **If anything is short, the card stops here:** no retrospective, no sweep, no pull request. The report names the shortfall with its command. That is a correct result.

### E5.2 — Retrospective (CODEX-34)
**Tier:** opus. **Depends on:** E5.1.
- `docs/retro/paizo-books-first-ten-retrospective.md` is written from `python3 scripts/retro.py summary --since <launch date> --json`, with the raw tally first, then what worked and what did not, then named changes for the next package. It has a **required section, "How the YouTrack process worked and did not"** (operator, 2026-12-09; `decisions.md` D-14), for discussion with the operator after the run. Source: every retro `note` event with tag `youtrack` (`python3 scripts/retro.py` listing for that subject, command in the section). It states: what worked; what failed or needed a workaround (agent writes, board adds, tags, states, links, search); how many cards were made mid-run; how many reconcile fixes the lead made (`correction` and `rework` events) and why; what the board showed the operator and what it missed; and open questions for the operator. Raw events first, then the reading.
- It is cited from `references/README.md` in the same commit.

### E5.3 — Sweep (CODEX-35)
**Tier:** haiku. **Depends on:** E5.2.
- `git worktree list | grep -c stc48` and `git branch -a --list '*stc48*'` before and after; every worktree and branch of this package with nothing unmerged is removed; found versus removed is in the receipt. Nothing outside the package is touched. Each agent's `$HOME/cargo-target/stc48-*` is gone: `ls $HOME/cargo-target | grep -c stc48` prints `0`.

### E5.4 — Architecture docs and release notes (CODEX-36)
**Tier:** sonnet. **Depends on:** E5.3.
- `docs/architecture/corpus-ingest.md` ("How to onboard a book") and `docs/architecture/rules-data-tables.md` ("Adding a new book") say the real path (`technical-design.md §6`) and no longer say ingestion is closed; "last verified" headers refreshed; the architecture truth-up tool runs and writes a block to `receipts.md` even if the diff is empty.
- `release-notes.md` is written for the package.

### E5.5 — Pull request, merge, alpha (CODEX-37)
**Tier:** haiku. **Depends on:** E5.4.
- The `tranche-48 → develop` pull request is open; checks are green; the lead merges it; the `develop` push pipeline (`publish-tester-release.yml`) is green on Linux, macOS and Windows. A red pipeline is a blocker, not a note. The lead never opens or merges `develop → test` or `test → main`.

### E5.6 — Graphify, last (CODEX-38)
**Tier:** haiku. **Depends on:** E5.5.
- Graphify runs against the final repo state (after the merge). Then `CODEX-1` is set to `Done`.

## 4. Epic E6: the sheet form (late requirement, 2026-12-11)

Runs before E2.2 (`decisions.md` D-19). Built for "fill the PDF form" (`decisions.md` D-16, not yet confirmed). Every E6
card follows `decisions.md` D-17 (no publisher file in the repo; "Pack A") and D-20 (write scope). The facts these cards
start from were **read, not run**, at `24d1af5c24` on 2026-12-11: `grep -n "fn print_document\|fn pack_print" apps/desktop/src-tauri/src/packs/character.rs`
(lines 480 and 592); `grep -n lopdf apps/desktop/src-tauri/Cargo.toml` (line 59, under `[dev-dependencies]`);
`grep -n RULES_VERSION crates/codex-pack/src/lib.rs` (`(1, 0)`). STC-47 changes print files before launch: each card re-reads.

### E6.1 — Read the sheet form and get the three rulings (CODEX-83)
**Tier:** opus. **Depends on:** E0.1. Read-only on this repo, except its receipt and `progress.md`.
- **Count the form** with a scratch program **outside the repo** (for example `lopdf`, which is already in the lock file). The file's place is in the handover file (`references/README.md`). The receipt has, each with its command: the number of form fields, the number per field type, the number per page (denominator: all fields of the form, 4 pages), and yes or no for each of: script, link, embedded file, launch or open action. **Counts only**: no field name, no text, no picture of the form goes in the receipt.
- **Does not cover:** what the form looks like when filled (E6.4 proves filling on a test form only; the real print is the pack repo's check).
- **If the form has no usable fields**, say so with the command. Then "fill" means "write text at fixed places over the page": the card writes that as a `correction` to `decisions.md` D-16 and to E6.2–E6.4, and asks with `needs-todd` before E6.2 starts.
- **The three rulings** (asked on CODEX-83 on 2026-12-11): what "template" means (D-16); the licence (D-21); the size (D-18). Each answer is copied to `progress.md ## Operator replies` with its date. No answer: the card is `blocked-escalated`; E6.2–E6.5 wait; the book cards do not.
- **Done when:** the counts are in the receipt and the three answers are in `progress.md`.

### E6.2 — Pack rules 1.1: one sheet form and a field map (CODEX-84)
**Tier:** opus. **Depends on:** E6.1.
- Test first. `RULES_VERSION` in `crates/codex-pack/src/lib.rs` goes to `(1, 1)`; every schema's `x-rules-version` follows. A minor only adds: **every pack valid under 1.0 is valid under 1.1 unchanged**, and a test loads the example pack as it was before this card to show it.
- A pack may hold **at most one** PDF form member, at one fixed member path, and a map from a form field name to exactly one of: an engine explanation row, a track (current and maximum), or a list of the records of named kinds. The map is data: it computes nothing (`docs/packs/sheet-layout.md`: "a layout is data, never code").
- The 50 MB limit and the other limits do not change (`decisions.md` D-18). `ReadError::NotData` lets the one new member type through and still refuses everything else.
- The pages `docs/packs/versions.md`, `sheet-layout.md` and `safety.md` say all of this, and say what a pack with **both** a form and a grid layout prints (the form prints; the grid layout still draws the sheet tab on screen).
- **Done when:** `python3 -m pytest scripts/tests/test_pack_rule_docs.py scripts/tests/test_pack_schema_examples.py scripts/tests/test_pack_sheet_layout.py` passes; a schema example with a form and a map passes; one without passes.

### E6.3 — Pack checker: refuse an unsafe form and a bad map (CODEX-85)
**Tier:** opus. **Depends on:** E6.2. **A trust boundary: no check is cut to save time.**
- Test first, one refusal test per rule, each with a small PDF **the test builds**. The checker refuses the whole pack, naming the member and the fix, when the sheet form: (1) holds a script; (2) holds a link or another action that leaves the file; (3) holds an embedded file; (4) holds a launch or open action; (5) is not a PDF by its bytes, or cannot be read; (6) is a second form in one pack. And when a map entry: (7) names a field the form does not have; (8) names a row, a track or a kind the pack does not have. **8 rules, 8 tests** (`grep -c` of the new error kinds against the test names, in the receipt).
- A clean form with a correct map passes. A form field the map does not name is allowed and stays empty (the player writes in it).
- Every new error kind is a row of `docs/packs/safety.md` (`scripts/tests/test_pack_rule_docs.py` fails otherwise).
- **Does not cover** (write it in the receipt): PDF features the eight rules do not name. The card lists what a reader such as `lopdf` exposes and says which objects it did not look at.
- **Done when:** the 8 tests went red for the intended reason and are green; `bash scripts/verify.sh --only packs-full` passes.

### E6.4 — Print: fill the form and save it (CODEX-86)
**Tier:** opus. **Depends on:** E6.3.
- Test first. In `pack_print` (`apps/desktop/src-tauri/src/packs/character.rs`): a pack with a sheet form prints by filling the form and saving the result as the sheet PDF. A pack with no form prints **the same as before** (the existing test `pack_print_example_character_prints_every_row_by_the_layout_and_the_foot_line` stays green, unchanged).
- **The print computes nothing.** Each value written is the engine row the screen shows. The test builds a small form, fills it for a test character, reads the saved file back, and each mapped field equals its engine row; then it changes one input of the character and the field moves with it (`AGENTS.md`: "a magnitude is not wired until it moves on the twin the player reads").
- **A value longer than its field is never cut silently.** The card picks one rule (shrink the text to fit, down to a named smallest size; or carry the rest to an added page), tests it, and writes it in `docs/packs/sheet-layout.md`.
- The pack's foot line (name, version, maker, licence line) still prints with a filled form, or the card says in `sheet-layout.md` why a form sheet does not carry it and asks with `needs-todd`.
- `lopdf` moves from `[dev-dependencies]` to `[dependencies]` in `apps/desktop/src-tauri/Cargo.toml`, or the card names another filler and the reason. No new crate for a few lines.
- No file under `apps/desktop/src/` changes (`decisions.md` D-20).
- **Done when:** the tests pass through `scripts/run_tests.sh`; `bash scripts/verify.sh --only desktop` passes; the four-check audit is clean.

### E6.5 — Example pack gets a small form; docs stay true (CODEX-87)
**Tier:** sonnet. **Depends on:** E6.4.
- The example pack (`docs/packs/example`) gets a small sheet form and its field map. A script in this repo builds the form (plain boxes and labels; no publisher art, no publisher font), and a test shows that a fresh build equals the stored file.
- `docs/packs/example_expected_rows.json` and the example's print test cover the form: the example character prints through it.
- `docs/architecture/rule-packs.md`, `docs/packs/README.md` and `docs/packs/ai-start-here.md` say a pack may carry a sheet form.
- **Done when:** `python3 -m pytest scripts/tests/test_pack_example.py` and `bash scripts/verify.sh --only packs-full` pass; audit 6 of `workflow-instruction.md §6` lists only the example form.
