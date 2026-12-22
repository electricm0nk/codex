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
| E0.3 | yes-after-E0.1 (beside E0.2) | sonnet | Intake step: package docs and YouTrack cards only. Makes Epic E7 (2026-12-14). |
| E7.11 | no; **first of E7, alone**, after E6.5 | opus | The tail review's findings; T-1 first. §5, `decisions.md` D-23. |
| E7.1, E7.3, E7.4, E7.5, E7.6, E7.8 | **yes, two at a time**, after E7.11 | opus (E7.4 sonnet) | Files disjoint by card (§5). Beside one book card: 3 lanes. |
| E7.9 → E7.10 | E7.9 after E7.5 and E7.6; E7.10 after E7.9 | opus | Share `spell_use.rs` (E7.5) and `character_hub.rs` (E7.6, E7.9, E7.10). |
| E7.2 → E7.7 | E7.2 after E1.10; E7.7 after E7.1 and E7.2 | opus | E7.2 regenerates `data/sheet_rules/**` and `data/corpus/**`. All of E7 is `Done` before E2.2. |
| E1.1 → E1.2 → … → E1.10 | **no**, one at a time, in this order | opus | Every book writes the shared files (book table, count pins, `data/sheet_rules/_*`). `decisions.md` D-7. |
| E2.1 | no | opus (read-only) | After E1.10. Fresh agent, no book-card context. |
| E2.2 | no | sonnet | After E2.1 and every card it raised, **and after E6.8 and E7.1–E7.11**. Runs the full gate. |
| E3.1 | **yes-always** (beside E0.2–E2.2) | opus | Reads the PCGen data, writes one file under `artifacts/epic_3/`. Own worktree. |
| E4.1 → E4.2 | no | opus | After E2.2. Waits on the testers' version; a question stops only these two and E5. |
| E8.1 | **yes-always** (beside any card) | opus | Late card (operator, 2026-12-16), §6. Writes the Linux install and packaging files only; no other card writes them. `Done` before E5. |
| E5.1 → E5.2 → … → E5.6 | no | sonnet / opus / haiku | Closure. E5.1 can stop it all. |
| E6.1 | **yes-after-E0.1** (beside E0.2–E1.10) | opus (read-only on the repo) | Gate of E6: counts the form, holds three operator questions. A waiting question stops E6.2–E6.5, then E2.2 and E5; the book cards go on. |
| E6.2 → E6.3 → E6.4 → E6.5 | no within E6; **yes** beside the book cards | opus, opus, opus, sonnet | Pack and print files only (`decisions.md` D-20). Must be `Done` before E2.2. Numbered last, not run last (`decisions.md` D-19). |
| E6.6 → E6.7 → E6.8 | no within E6; **yes** beside the book and E7 cards, after E6.5 | opus, opus, sonnet | The follow-up of 2026-12-14 (`decisions.md` D-24): one widget, check boxes, groups. D-20 files only. An E6 card takes one of the 3 cargo lanes: while it runs, one E7 card (not two) runs beside the book card. Must be `Done` before E2.2. |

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

**E7 against E1 and E6.** No E7 card writes an E1 shared file, except E7.2 (the `data/sheet_rules/**` and `data/corpus/**`
regeneration), which runs after E1.10. No E7 card writes an E6 file (`decisions.md` D-20). The E7 files are listed per card in
§5, one writer per file; the shared difference lists are settled by the rebase rule in §5's head.

**Counts.** 8 epics, 43 cards: E0 3, E1 10, E2 2, E3 1, E4 2, E5 6, E6 8, E7 11 (`awk '/^### E[0-9]+\.[0-9]+/{n++} END{print n}' epic-breakdown.md` → 43).

## 2. The book criterion (B1–B9), used by E1.1–E1.10

A book card is `complete` only when all nine hold for **its** book. `<id>` is the data folder name, `<line>` its PCGen folder.
Commands run from the repo root, inside the card's worktree, through the test door `scripts/run_tests.sh` where it runs tests.

- **B1. Table and inventory.** `<id>` is a row in `BOOK_DIRS` (`crates/codex-ingest/src/pcgen_import/system_books.rs`), in sorted
  order. `python3 scripts/book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json --book <id>` ran (it adds `<id>` to the books already in the file), and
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

### E0.3 — Intake: cards for the work STC-47 left (CODEX-88)
**Tier:** sonnet. **Depends on:** E0.1. Package docs and YouTrack cards only; no shipping code. Made mid-run on 2026-12-14
from the lead's line in `progress.md`.
- Every figure copied from `docs/stc/stc-48-intake.md` item 4 is re-derived first (`awk -f artifacts/epic_7/part.awk artifacts/epic_7/stc47-table.tsv` → 436 in R1 to R7).
- One intake card (`Feature`, tag `STC-48-intake`, on the sprint) and one work card per packet R1 to R11 (`Task`, subtask
  of `CODEX-1`, `Open`, on the sprint, `relates to` the intake card); then the intake card is `Done` with a comment naming them.
- Item 5 of the intake file is decided (in this package only if the file says so); the branch `stc47/mix` is decided.
- Epic E7 (§5) and the package docs are written in one landing; `bash scripts/verify.sh --only doc-links` passes.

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
**Tier:** sonnet. **Depends on:** E2.1 and its cards; E6.5 and E6.6 to E6.8; E7.1 to E7.11 (§5).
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
**Tier:** sonnet. **Depends on:** E2.2, E3.1, E4.2, E6.6 to E6.8, E7.1 to E7.11.
- Every Definition of Done row in `scope-draft.md §4` is checked with its command and its output is in the receipt. Rows 1–9 and row 14 (E7) first; then row 10: every work card `Done`, every `STC-48-intake` card is `Done` with a comment that names its work cards and each of those work cards is `Done`, `project: CODEX tag: needs-todd #Unresolved` empty. Row 11: the retrospective section on the YouTrack process exists (E5.2). Row 13: the commands of `acceptance-and-verification.md §1` row 13.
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
- The 50 MB limit and the other limits do not change (`decisions.md` D-18; **overturned by D-25: card CODEX-137 raised the pack limit to 500 MB and gave the form a 100 MB limit**). `ReadError::NotData` lets the one new member type through and still refuses everything else.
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

### E6.6 — Rules 1.1 extended: one widget, check-box groups; the checker (CODEX-132)
**Tier:** opus. **Depends on:** E6.5. The design is `technical-design.md §8.1`; `decisions.md` D-24. **A trust boundary: no
check is cut to save time.**
- **First:** `git tag --contains bfb78724d0` prints nothing (1.1 is in no build). If it prints a tag, the step is 1.2, not 1.1:
  write that as a `correction` to `technical-design.md §8.1` and D-24, tag `todd-review`, and go on with 1.2.
- Test first. `docs/packs/schema/form.schema.json` gains `widgets` and `groups` (the shapes of `§8.1`); `fields` becomes
  optional and a map holds at least one of the three. `RULES_VERSION` stays `(1, 1)`; every schema keeps `x-rules-version`
  `1.1`. **Every map valid today stays valid**: the example's `form/fields.json` and `schema/examples/valid/form-fields.json`
  pass unchanged; a new valid example uses all three shapes.
- `codex_pack::form_fields(form)` lists, per full field name, the field's type (text, check box, other), its widgets in
  `/Kids` order (index from 0; a field that is its own widget has index 0 only), each widget's page, and each check box
  widget's on-state names. `form_field_names` stays, built from it. This is the **one** definition of the widget index; the
  print (E6.7) reads it.
- Three new error kinds, a row each in `docs/packs/safety.md`: `LinkError::FormNoSuchWidget`, `FormFieldKind`,
  `FormWidgetTwice` (`§8.1`, the checker table). Each line names `form/fields.json::<path>` (`widgets/0`, `groups/1/boxes/2`)
  and a fix.
- **One test per refusal, ten**, in `crates/codex-pack/tests/links.rs`, each on a form `tests/common/mod.rs` builds (a text
  field with three widgets, a check box field with two widgets, four one-widget check boxes, one check box with no on state):
  `links_a_widget_entry_naming_no_field_is_refused_form_no_such_field`,
  `links_a_widget_entry_past_the_fields_widgets_is_refused_form_no_such_widget`,
  `links_a_widget_entry_on_a_check_box_is_refused_form_field_kind`,
  `links_a_widget_entry_naming_no_row_is_refused_form_no_such_target`,
  `links_a_group_box_naming_no_field_is_refused_form_no_such_field`,
  `links_a_group_box_past_the_fields_widgets_is_refused_form_no_such_widget`,
  `links_a_group_box_on_a_text_field_or_a_box_with_no_on_state_is_refused_form_field_kind`,
  `links_a_group_filled_from_no_row_or_track_is_refused_form_no_such_target`,
  `links_a_group_filled_from_kinds_or_with_no_box_is_refused_form_map`,
  `links_one_widget_filled_by_two_entries_is_refused_form_widget_twice`. Plus one that passes: a map with all three shapes
  on that form, and `form_fields` giving the three-widget field indexes 0, 1, 2 on the pages the test placed them.
- `docs/packs/sheet-layout.md` "The sheet form": the three shapes, the widget index rule, a group's rule, the checker's
  refusals, with an invented example the doc test checks (`scripts/tests/test_pack_sheet_layout.py`). How the print fills
  them is E6.7's text. `docs/packs/versions.md`: the 1.1 row names the widget and group shapes.
- **Done when:** `scripts/run_tests.sh -- bash -c 'cargo clippy -p codex-pack --tests -- -D warnings && cargo test -p codex-pack'` passes;
  `grep -cE '^fn links_(a_widget_entry|a_group|one_widget)_.*_(form_no_such_field|form_no_such_widget|form_field_kind|form_no_such_target|form_map|form_widget_twice)\(' crates/codex-pack/tests/links.rs` → `10`;
  `python3 -m unittest scripts.tests.test_pack_rule_docs scripts.tests.test_pack_schema_examples scripts.tests.test_pack_sheet_layout` OK;
  `bash scripts/verify.sh --only packs-full` passes; `python3 scripts/test_inventory.py check` ok; audit 6 adds no `.pdf`.
- **Does not cover** (write it in the receipt): the print (E6.7); the real Pack A form (outside the repo).

### E6.7 — Print fills one widget, check boxes and groups (CODEX-133)
**Tier:** opus. **Depends on:** E6.6.
- Test first, in `apps/desktop/src-tauri/src/packs/form.rs` (and `character.rs` only where the values reach the fill). The
  fill reads widgets through `codex_pack::form_fields` (E6.6); its own walk of the field tree is replaced, so the checker
  and the print cannot count widgets differently.
- A `widgets` entry fills **that widget only**: its appearance, by the rule of today (size, `…`, the added page, a
  warning). The field's `V` is not written. Test: fill widget 2 of a three-widget field; read back: widget 2 shows the
  value, widgets 0 and 1 do not.
- A group: the number is the engine row's value, or the track's `<name>.current` row. Box *i* (from 1) is on when *i* ≤ the
  number: `/AS` = the widget's on state; else `/AS /Off`. A whole-field box ref also sets the field's `V`. Test: read back
  each box's `/AS`.
- **A number the group cannot show** (not a whole number, below 0, more than its boxes): marks no box or every box, prints
  the value whole on the added page under the group's first field name, and returns a warning naming the group and the
  page. One test for each of the three.
- **It moves with the character:** the test changes the test character's track current and the number of marked boxes
  follows (`AGENTS.md`: "a magnitude is not wired until it moves on the twin the player reads").
- The filled copy sets `/NeedAppearances false` in the form's `/AcroForm` (test reads it back).
- Unchanged and green, no edit to their bodies: `a_form_is_filled_from_engine_rows_and_reads_back_field_by_field`,
  `a_value_longer_than_its_field_ends_in_an_ellipsis_and_prints_whole_on_an_added_page`,
  `a_map_naming_a_field_that_is_not_text_is_refused_by_name`,
  `pack_print_with_a_sheet_form_fills_each_mapped_field_with_its_engine_row`,
  `pack_print_example_character_prints_every_row_by_the_layout_and_the_foot_line`,
  `pack_print_example_character_fills_the_example_form`.
- `docs/packs/sheet-layout.md` "How the form prints": one widget, check boxes, groups, the number rule, `NeedAppearances`.
- No file under `apps/desktop/src/` (`decisions.md` D-20); no new crate.
- **Done when:** `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked packs::'` passes;
  `bash scripts/verify.sh --only desktop` passes (its local run is waived by D-26: the pull request check runs the desktop stage; the tests that read the changed files stand); the four-check audit is clean;
  `git diff --name-only origin/tranche-48...HEAD -- apps/desktop/src/ | wc -l` → `0`.
- **Does not cover:** what a viewer draws (the proof is the read-back); the real Pack A form.

### E6.8 — Example pack: one check box and one group; docs stay true (CODEX-134)
**Tier:** sonnet. **Depends on:** E6.7.
- `scripts/build_example_form.py` adds to the example form one single check box and one group of at least three check
  boxes, where one printed box holds two widgets (two fields, one over the other: the map names one), plain boxes in
  standard Helvetica. A fresh build equals the stored `docs/packs/example/form/sheet.pdf` (the existing test).
- `docs/packs/example/form/fields.json`: the single box filled from an engine row of the example (a `groups` entry of one
  box), the group from the `Oil` track. `docs/packs/example_expected_rows.json` `form_fields` holds each box's state for
  the sample character; `pack_print_example_character_fills_the_example_form` reads them back.
- `docs/packs/README.md`, `docs/packs/ai-start-here.md` (step 7), `docs/architecture/rule-packs.md` say a map may name one
  widget and fill check boxes and groups.
- **Done when:** `python3 -m unittest scripts.tests.test_pack_example` OK;
  `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked packs::'` passes;
  `bash scripts/verify.sh --only packs-full` passes; audit 6 lists only `docs/packs/example/form/sheet.pdf`, built by
  `scripts/build_example_form.py`, under 200000 bytes.
- **Does not cover:** the real Pack A form, and how any viewer draws the boxes.

## 5. Epic E7: the import rows moved from STC-47 (intake step E0.3, 2026-12-14)

Source: `docs/stc/stc-48-intake.md` item 4 = `../stc-47-pcgen-import/forward-scope-register.md` §8 (STC-47 decisions
§7.13 to §7.15). Intake card CODEX-89 (`STC-48-intake`); `decisions.md` D-23. One card per packet: E7.n is packet Rn.
The intake text's paths were checked against the tree by E0.3; four were wrong and are corrected below (E0.3 receipt).

**Run order** (`decisions.md` D-23). E7 starts after E6.5 (the lead's line of 2026-12-14 in `progress.md`): with one book
card running, two E7 cards at a time fill the three cargo lanes (`workflow-instruction.md §2.1`).
1. **E7.11 (R11) first, T-1 first inside it**, alone.
2. Then E7.1, E7.3, E7.4, E7.5, E7.6, E7.8 may run **two at a time**, in any pairing.
3. E7.9 after E7.5 and E7.6; E7.10 after E7.6 and E7.9 (they share `spell_use.rs` and `character_hub.rs`).
4. E7.2 after E1.10 (it regenerates `data/sheet_rules/**` and `data/corpus/**`, which every E1 card writes); E7.7 after
   E7.1 and E7.2.
5. All eleven are `Done` before E2.2 starts.

**Shared commands** (repo root). `E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7`. `$E/part.awk` and the frozen
STC-47 table `$E/stc47-table.tsv` (`git show 3dc9117b4c:docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv`)
are committed by E0.3. `D0=$E/stc47-table.tsv`.

```
ROWS()  { awk -v P=$1 -f $E/part.awk $D0 | awk 'END{print NR}'; }                 # population at the start
MECH()  { awk -v P=$1 -f $E/part.awk $D0 | cut -f5 | sort | uniq -c; }            # rows per mechanism
LEFT48(){ awk -F'\t' 'NR==FNR{k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' <(awk -v P=$1 -f $E/part.awk $D0) tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'; }
```

**Counts** (E0.3, at `tranche-48` `21076091a8`): `awk -f $E/part.awk $D0` -> R1 39, R2 140, R3 84, R4 35, R5 16, R6 14,
R7 108, total 436, no `UNASSIGNED` (denominator: the 436 rows of `$D0`, `awk 'FNR>1' $D0 | awk 'END{print NR}'` -> 436).
`LEFT48 R<n>` equals `ROWS R<n>` for all seven at the start.

**What a ruled row needs (every row packet).** Only where the printed rule shows the oracle departs from it (STC-47 D-41,
§7.11 answer 1): a line in `scripts/oracle_harness/pcg_import_parity/explained.tsv` (import) or `explained_desktop.tsv`
(sheet), whose decision column cites `Q-E1.7-<n>`, `Q-5c` or `answer 1, decisions.md §7.11 (<book> <rule>)` with the rule
text quoted. Then `python3 -I scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` exits 0 and
`awk -F'\t' 'FNR>1 && ($6=="" || $6 !~ /(Q-[A-Z0-9.-]+|answer [0-9]+)/)' scripts/oracle_harness/pcg_import_parity/explained*.tsv | awk 'END{print NR}'`
prints 0. No row is ruled only to close a card. Where the oracle is right, the row is engine work.

**Files every row packet shares.** `tests/fixtures/pcg_characters/differences-sheet.tsv`, `differences-import.tsv`,
`difference-count.txt`, and the two `explained*.tsv`. A packet only deletes its own rows from the lists (and appends
ruled rows); after `git rebase origin/tranche-48` the count is re-derived, never merged by hand:
`awk 'FNR>1' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}' > tests/fixtures/pcg_characters/difference-count.txt`
(436 at the start: the count is the row total of the two lists). Then the two comparison tests run again.

**Acceptance form (every row packet E7.1 to E7.7).** `test "$(LEFT48 R<n>)" = 0 && echo R<n>_OK`, after the run that
re-pins the lists; the two comparison tests pass with the oracle present (`crates/codex-ingest/tests/pcg_import_parity.rs`,
`apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`). **Does not cover:** a new row a packet's change adds in another
packet's mechanism, because `$D0` is frozen; the full run of E2.2 and its fate join against `$D0` catch it.

**Partition against E1 and E6.** The E1 shared files (§1) are written by no E7 card except E7.2 (the `data/sheet_rules/**`
and `data/corpus/**` regeneration), which therefore runs after E1.10. The E6 files (`decisions.md` D-20) are written by no
E7 card. `docs/testing/test-inventory.tsv` is shared the way §1 says. E7.5 writes one frontend file,
`apps/desktop/src/characterHub/spellDialogModel.ts`: before it writes, `git log --oneline origin/develop..origin/tranche-49 -- <that file>`;
a line there means STC-49 changed it, and the card rebases on it rather than overwrite.

### E7.1 — R1: weapon and armour numbers in the engine, 39 rows (CODEX-90)
**Tier:** opus. **Depends on:** E7.11. **Size:** M.
- **Population:** `ROWS R1` -> 39; `MECH R1`: weapon-attack-total 21 (marksman 8, kineticist 6, ninja 4, pf_Paladin 2,
  shifter 1), weapon-damage-ability 6, armour-or-shield-bonus-of-an-item 3, natural-armour-bonus 3, thrown-weapon-line 2,
  weapon-with-no-codex-row 2 (alchemist splash: Throw Anything), the pf_Rogue Disable Device pair 2 (skill-parts-no-engine-row 1,
  worn-item-skill-bonus 1; Codex 2 lower: masterwork tools). Also the Power Attack on the pf_Paladin heavy flail line and
  Weapon Finesse on the ninja's two-weapon line.
- **Files (this card only):** `src/rules_core/pilot_compute_corpus.rs`, `src/rules_core/damage_total.rs`,
  `src/rules_core/equipment_effects.rs`, `src/rules_core/pilot_compute/combat.rs` (after E7.11's T-2),
  `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`; plus the shared list files above.
- **Ruled rows:** candidates are the splash Throw Anything rows and the composite bow Strength rating, if the rule text shows the oracle departs.
- **Acceptance:** `test "$(LEFT48 R1)" = 0 && echo R1_OK`.
- **Does not cover:** the acceptance form's line above.

### E7.2 — R2: converter grants, gear weights and the load that follows them, 140 rows (CODEX-91)
**Tier:** opus. **Depends on:** E7.11, E1.10. **Size:** M-L.
- **Population:** `ROWS R2` -> 140; `MECH R2`: special-ability-no-engine-row 53 (resistances, Skilled, trapfinding, rage,
  bonus feats; 21 builds), gear-weight-not-read 34 (the non-SF builds; `.COPY=` EQMOD loss),
  load-and-carried-weight-no-engine-row 32 (follows gear weights), the oracle build's load rows 16 (armour-check-penalty 7,
  skill-parts-no-engine-row 7, armour-and-shield-lines-no-engine-row 2: its sheet load is Light against Medium because of
  gear weight), class-granted-bonus-feats 3, class-spell-not-imported 2.
- **Files (this card only):** `crates/codex-ingest/src/pcgen_import/ir_converter.rs`,
  `crates/codex-ingest/src/pcgen_import/sheet_rule/**`, `crates/codex-ingest/src/pcgen_import/lst_parser/**`, one
  regeneration of `data/sheet_rules/**`, and `data/corpus/**` through its generator only (the lead's grant for the corpus
  write is this card). E7.7 takes `sheet_rule/convert.rs` after this card is `Done`.
- **Ruled rows:** none expected; these are import or data gaps.
- **Acceptance:** `test "$(LEFT48 R2)" = 0 && echo R2_OK`; `gen_settled_corpus --check` and `rules_tables_package --check` exit 0.
- **Does not cover:** the acceptance form's line above; a book E1 added after this card's regeneration (none: it runs after E1.10).

### E7.3 — R3: the importer: drone, feat and spell choices, SF names, 84 rows (CODEX-92)
**Tier:** opus. **Depends on:** E7.11. **Size:** L (long pole two).
- **Population:** `ROWS R3` -> 84; `MECH R3`: drone-values-not-on-the-import 59 (sf_mechanic_drone: every drone value is
  absent on the Codex side), spell-only-codex-holds 6, feat-only-codex-holds 5, feat-target-not-resolved 4,
  feat-target-only-codex-holds 3, SF ability names 5, SF bulk and credits 2.
- **Files (this card only):** `crates/codex-ingest/src/pcg_import/**`, and the print path for the drone if it needs one
  (named in the receipt before it is written).
- **Ruled rows:** the drone's 59 need an engine feature (STC-47 §7.11 Q3) or an operator ruling; a lead may not rule them.
  Operator away: the card builds the feature (the recommended option) and says so with `needs-todd`.
- **Acceptance:** `test "$(LEFT48 R3)" = 0 && echo R3_OK`.
- **Does not cover:** the acceptance form's line above; a drone build other than the one committed sample.

### E7.4 — R4: the comparison's readers, 35 rows (CODEX-93)
**Tier:** sonnet. **Depends on:** E7.11. **Size:** S-M.
- **Population:** `ROWS R4` -> 35; `MECH R4`: gear-weight-not-read 23 (sf_mechanic 19, sf_soldier 4: no bulk read on the
  Codex side), weapon-with-no-codex-row 8 (skald's shifter claw line is absent on the Codex side), the Perception pair 4
  (cryptic and gunslinger, skill-parts-no-engine-row 2 and worn-item-skill-bonus 2; Codex 3 higher: Falcon's Aim, which the
  oracle omits; check it against Q-E1.7-9).
- **Files (this card only):** `crates/codex-ingest/tests/pcg_import_parity.rs`,
  `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `scripts/oracle_harness/pcg_import_parity/**` other than the two
  shared `explained*.tsv`.
- **Ruled rows:** the Perception pair, if Q-E1.7-9's rule covers it (cite `Q-E1.7-9`).
- **Acceptance:** `test "$(LEFT48 R4)" = 0 && echo R4_OK`.
- **Does not cover:** the acceptance form's line above.

### E7.5 — R5: casting numbers, 16 rows (CODEX-94)
**Tier:** opus. **Depends on:** E7.11. **Size:** S-M.
- **Population:** `ROWS R5` -> 16; `MECH R5`: per-spell-numbers-no-engine-row 7 (pf_Paladin prepared times 2, psion Detect
  Psionics 2, unchained_summoner SLA 3), casting-total-unattributed 6 (hunter known 5, vitalist level 0 known 1),
  casting-no-engine-row 2, psionic-manifesting-numbers 1.
- **Files (this card only):** `src/rules_core/pilot_compute/class_casting_tables.rs`,
  `src/rules_core/pilot_compute/class_hunter_cavalier_swashbuckler.rs`,
  `src/rules_core/pilot_compute/spellcasting/spell_use.rs` (E7.9 takes it after), `apps/desktop/src/characterHub/spellDialogModel.ts`
  (the STC-49 check of the partition paragraph first).
- **Ruled rows:** vitalist level 0 is a D-41 candidate once the rule text is read.
- **Acceptance:** `test "$(LEFT48 R5)" = 0 && echo R5_OK`.
- **Does not cover:** the acceptance form's line above.

### E7.6 — R6: the hub's speed and skill rows, 14 rows (CODEX-95)
**Tier:** opus. **Depends on:** E7.11. **Size:** S.
- **Population:** `ROWS R6` -> 14; `MECH R6`: skill-parts-no-engine-row 9 (bard and skald Knowledge parts 8, pf_Rogue
  Knowledge Geography rank 12/1, from the headband), class-speed-bonus 3, armour-or-load-slows-speed 1, item-granted-skill-ranks 1.
- **Files (this card only):** `apps/desktop/src-tauri/src/character_hub.rs` (`land_speed_row`, the Knowledge reader;
  E7.9 and E7.10 take it after), `apps/desktop/src-tauri/src/character_custom.rs`.
- **Ruled rows:** none expected.
- **Acceptance:** `test "$(LEFT48 R6)" = 0 && echo R6_OK`.
- **Does not cover:** the acceptance form's line above.

### E7.7 — R7: the creature race on the sheet, 108 rows (CODEX-96)
**Tier:** opus. **Depends on:** E7.1, E7.2. **Size:** L (long pole one).
- **Population:** `ROWS R7` -> 108; `MECH R7`: creature-race-not-on-the-sheet 100 (all on pf_goldielocks: abilities,
  natural attack lines, senses, DR, fly speed, the Colossal load, and the scores, saves and skills that follow from them),
  natural-attack-as-a-gear-line 8.
- **Files (this card only):** the creature-race path under `src/rules_core/pilot_compute/` (named in the receipt before it
  is written), and the HD band in `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` (E7.2's file, taken after E7.2).
- **Ruled rows:** none; an engine feature (STC-47 §7.11 Q3).
- **Acceptance:** `test "$(LEFT48 R7)" = 0 && echo R7_OK`.
- **Does not cover:** the acceptance form's line above; creature races other than the one committed build.

### E7.8 — R8: same record name in two books: the 61 names of D-51, T-3, and the variant-feat names (CODEX-97)
**Tier:** opus. **Depends on:** E7.11. **Size:** M.
- **Population:** the 61 names of `../stc-47-pcgen-import/artifacts/tail/d51-names.tsv` (4 header lines, 62 rows of kind,
  name, book today, newest book; the one feat, Aquatic Combatant, is settled by D-51): `awk -F'\t' 'NF==4 && $1!="feat"' <list> | awk 'END{print NR}'`
  -> 61; by kind (`awk -F'\t' 'NF==4 && $1!="feat"{n[$1]++} END{for(k in n)print k, n[k]}' <list>`): equipment 22,
  ability 15, monster 9, companion 6, class_feature 3, race_trait 3, internal_flag 1, skill 1, trait 1. The card first copies
  the list to `$E/d51-names.tsv` with a fifth column, the ruling.
  Taken in from the other packets (`decisions.md` D-23), because they are the same question in the same files: **T-3**
  (Feral Combat Training now resolves to a later publisher's different feat; from R11), the **label that shadows a slug in
  the feat prerequisite index** (6 variant-book feat names; the `shortcut:` at `src/rules_core/feat_prereqs.rs`; from R10) and
  the **21 names where the variant feat wins over the original** (from R10).
- **Files (this card only):** `src/rules_core/sheet_rule.rs` (`SheetRulePackage::find`, `BOOK_SOURCE_DATES`), its twin
  `src/rules_core/feat_prereqs.rs` (`feat_rule_index`), `tests/corpus_catalogs/sheet_rule_book_collision_census.rs`, `$E/d51-names.tsv`.
- **Rulings:** per kind, newest printing wins or today's order kept with the rule or printing it rests on. Operator away:
  the card takes its recommended option and comments it with `needs-todd` ("decided without the operator, may be overturned").
- **Acceptance:** `awk -F'\t' 'NR>1 && $5==""' $E/d51-names.tsv | awk 'END{print NR}'` -> 0 (every one of the 61 has a
  ruling); T-3 and the 21 variant names are ruled in `$E/d51-names.tsv` or a sibling list; the `shortcut:` line about a slug
  key another record's label took is gone (`git grep -n 'shortcut: a slug key another record' src/` prints nothing) and the
  Fighter catalog count is re-pinned with its command; `every_skill_bonus_feat_is_counted` and the collision census test
  pass; every count the ruling moves is re-pinned with its command.
- **Does not cover:** names that collide only across case or spacing; kinds outside the list.

### E7.9 — R9: review-4 findings still open: R4-5, R4-10, R4-11, R4-12 (CODEX-98)
**Tier:** opus. **Depends on:** E7.11, E7.5 (`spell_use.rs`), E7.6 (`character_hub.rs`). **Size:** S-M.
- **Population:** 4 findings, from `../stc-47-pcgen-import/artifacts/batch_4/review-run-4.md` §2.
  R4-5 (an item spell's DC takes the lowest level on any class list, `lowest_spell_level`; 4 ruled rows
  `spell.helmoftelepathy.0.detectthoughts.dc` rest on it): a ruling on which list gives "the spell's level", then a test.
  R4-10 (creatures created before `dfb17bea87` keep unadjusted scores): a load-time migration and an old-save test.
  R4-11 (an item's `Attack` line reaches ranged lines only): fold it into the melee lines, with a test.
  R4-12 (a converter test skips typed `WEAPONPROF=` chains without a count): a pinned count.
- **Files (this card only):** `src/rules_core/pilot_compute/spellcasting/spell_use.rs`,
  `apps/desktop/src-tauri/src/character_hub.rs`, `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs`,
  `crates/codex-ingest/tests/rules_core_equipment_record_via_converter.rs`.
- **Acceptance:** `git grep -n "shortcut: an \`Attack\` line here reaches the ranged lines only" src/ | awk 'END{print NR}'` -> 0;
  the R4-5 ruling is a line in `decisions.md` and the 4 helm rows are re-ruled or closed; R4-10's old-save test and R4-12's
  pinned count exist and pass.
- **Does not cover:** saves older than the oldest committed fixture save.

### E7.10 — R10: what the STC-47 tail and its close-out left (CODEX-99)
**Tier:** opus (the starter seed is app code); the script items are mechanical. **Depends on:** E7.11, E7.6, E7.9 (`character_hub.rs`). **Size:** S-M.
- **Population:** 8 items of the R10 table in `../stc-48-intake.md` item 4 (10 rows there: the two feat-index rows went to
  E7.8, `decisions.md` D-23):
  1. UI smoke rows `import-errors-section`, `import-report-decline`, `load-restore-starter-characters`: route ui-smoke through
     `scripts/run_tests.sh` to a box with Xvfb; then `RUN_DESKTOP_AGENT=<agent> node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline,load-restore-starter-characters` from `apps/desktop` passes.
  2. The imported seventh starter does not seed in a fresh data root (`Failed to seed default character: ... did not compute`;
     6 characters, not 7): a fresh data root holds 7 characters at launch.
  3. Local sample reads (`CODEX_SAMPLE_DIR`): **needs the operator's sample folder**; the card asks with `needs-todd` and the
     rest goes on. Acceptance when supplied: `CODEX_SAMPLE_DIR=<dir> python3 -I scripts/pcg_line_census.py --check` exits 0 with `sample_files=38`.
  4. `scripts/reclaim.sh` does not scan `~/cargo-target`: a reclaim selftest case lists a build folder of a merged tree.
  5. The door's lock limit (14400 s) is shorter than a full run (20521 s, STC-47 run 5): the limit covers a full run, or a
     full run renews its lock; a test in `scripts/tests/test_run_tests.py`.
  6. A slow stage run through the door writes its per-test log to the guest's `/tmp`: the stage log names each failed test.
  7. Whether the operator-file test and the oracle pilot parity tests compared or skipped on the guest: the test log shows a compare line.
  8. `verify.sh --release` leaves its own tree dirty (the retro event lands in the release tree): send the event to the
     caller's tree; a release-check selftest runs the release branch on a temp repo with retro on and finds
     `git -C <release tree> status --porcelain` empty. **No full `verify.sh --release` run** (`AGENTS.md` rule 10;
     `decisions.md` D-23). The one-off cleanup of the release tree is the operator's.
- **Files (this card only):** `apps/desktop/src-tauri/src/character_hub.rs` (the imported starter) and the gear modifier
  offer lists it names in the receipt; `scripts/reclaim.sh` and its selftest; `scripts/run_tests.sh`,
  `scripts/tests/test_run_tests.py`; `scripts/verify.sh`; `scripts/retro.py`.
- **Acceptance:** each item's line above prints or passes; item 3 is `Done` or waits on a `needs-todd` comment that names it.
- **Does not cover:** the release check itself (rule 10); guests the card did not run on.

### E7.11 — R11: the tail review's findings T-1, T-2, T-4, T-5, T-6 (CODEX-100)
**Tier:** opus. **Depends on:** E6.5 (the lead's line of 2026-12-14). Runs first in E7, alone; T-1 first. **Size:** M.
- **Population:** 5 findings of `../stc-47-pcgen-import/artifacts/tail/review-run-5.md` §2 (read-only review of
  `stc47/batch1` at `3dc9117b4c`); T-3 went to E7.8 (`decisions.md` D-23).
  **T-1 (high):** a mutation's response computes the Armor Class from the second load (`pf1_adapter.rs`
  `mutate_saved_character_gated_at_root`): pf_Rogue (Halfling, 36.91 lb against a light limit of 37) shows AC 27, then 24
  after adding a skill rank. **T-2 (medium):** the CMD row's words state a class bonus its number does not hold (the headless
  path calls `worn_defense(input, None, encumbered)`). **T-4 (low):** the onboarding checker drops `race` from the oracle's
  kinds when `data/corpus/<book>/race` is absent. **T-5 (low):** Recompute can write the sets file. **T-6 (low):** worn
  barding reads as armour.
- **Files (this card only):** `apps/desktop/src-tauri/src/pf1_adapter.rs`, `apps/desktop/src-tauri/src/character_hub.rs`
  (T-1, T-5), `src/rules_core/pilot_compute/combat.rs` (T-2), `scripts/book_onboarding_check.py` and
  `scripts/tests/test_book_onboarding_check.py` (T-4; the E1 cards run the checker but do not write it, §2 B2),
  `src/rules_core/pilot_compute/class_shared_core.rs` (T-6).
- **Acceptance:** T-1 has a test of a mutation response's Armor Class under a near-limit load that fails before the fix and
  passes after; T-2 has a twin test that passes the corpus on the corpus side; T-4, T-5 and T-6 each have a test or a
  recorded ruling.
- **Does not cover:** the create, clone and import responses and the draft preview's load named in T-1's scenario, unless
  the card's test reaches them (it says which); T-3 (E7.8).

## 6. Epic E8: the Linux AppImage start (late card, operator, 2026-12-16)

The operator's full text is the description of CODEX-171. This section holds the package rules for it.

### E8.1 — The Linux AppImage starts on a Wayland host; the menu entry keeps a launch setting (CODEX-171)
**Tier:** opus. **Depends on:** nothing. **Receipt:** `artifacts/epic_8/E8.1_cycle_receipt.md`.

**Seen** (operator's machine: CachyOS/Arch, Niri): the AppImage stops with `Could not create surfaceless EGL display:
EGL_BAD_ALLOC`. It starts when the host's own Wayland client library is loaded first (`LD_PRELOAD` of the host's
`libwayland-client.so.0`, for this app only). Software drawing then works; hardware drawing does not.

**Why the manual fix does not stay:** `apps/desktop/src-tauri/src/update/self_install.rs`: `desktop_entry_text` writes an
`Exec` line that starts the AppImage directly, `ensure_desktop_integration` writes the entry again whenever it differs,
and every start calls `integrate`. One good start removes the user's change (`grep -n 'fn desktop_entry_text\|fn
ensure_desktop_integration\|fn integrate\|fn write_if_different' apps/desktop/src-tauri/src/update/self_install.rs`).

**Work:**
1. Find the cause in the shipped artifact, not from the report alone: which Wayland client library the AppImage holds,
   and why it fails with the host's EGL. Download the current release AppImage and look inside it. Write the cause in
   the receipt with the commands.
2. Fix the packaging or the start of the AppImage, so that the shipped app starts with no user change. Not allowed: a
   fixed `/usr/lib` path as the fix for all Linux, the sandbox turned off, a global `LD_PRELOAD`.
3. The menu entry: say which fields the app owns and which the user may change, and keep a supported user change
   across a start and across an update. The move of the install path and the repair of a stale entry stay.
4. Every way the app starts: the menu entry, the AppImage run directly, the start after self-install, the start after
   an update. A fix of the menu entry alone is not enough.
5. Tests first: a start repeated twice leaves a supported user change in place; a stale path is still repaired; the
   existing tests that ask for "every different entry is written again" change with the rule. Tests are named by
   function. Each new test file gets its row in `docs/testing/test-inventory.tsv`.

**Done when:**
- The unit tests of `update::self_install` pass (`python3 scripts/affected_tests.py --base origin/tranche-48` names the
  commands), and the picker's other commands for the changed files pass.
- A packaged AppImage is built from the card's commit and looked at: the receipt shows which Wayland library it holds
  or loads, with the command. This build is the one long run of the card (AGENTS.md rule 10: once, with this reason).
- The receipt holds one table of the operator's acceptance lines: each line `proved` (with the command and what was
  seen) or `not proved here` (with the reason). A process that stays alive, an exit code 0 or an empty window is not
  "a drawn screen". Hardware drawing and software drawing are two rows.
- The agent has no CachyOS machine. It tries to make the fault on a test guest or a container with a newer Wayland
  library than the AppImage holds, and says in the receipt what it tried. Every line it cannot prove goes, word for
  word, into `artifacts/epic_8/E8.1_release_handoff.md` with the exact steps for the operator's machine, and into a
  TODD REVIEW block at the top of CODEX-171 (tag `todd-review`). The card then closes on what is proved here.
- `artifacts/epic_8/E8.1_release_handoff.md` holds: the cause, the fix, the tests, the result of the packaged build,
  the lines not proved. Card E5.4 copies it into the release notes.
- User data (campaigns, characters, preferences, the installed-state file) is not written by the change: the receipt
  names the files the change writes at start.

**Does not cover:** hardware drawing on the operator's machine (reported, not fixed here); Windows and macOS; a host
with no Wayland.

