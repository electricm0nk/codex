# System lanes: the parked books of the PCGen game systems other than Pathfinder and Starfinder

This folder is the record of the system lanes: the lane tools run on the PCGen data of 11 game systems
(`python3 -c 'import sys;sys.path.insert(0,"scripts");import system_lane as S;print(sorted(S.SYSTEMS))'`:
35e, 3e, 5e, darwins_world_2, deadlands, fantasy_craft, gaslight, modern, sagaborn_rpg, sidewinder, spycraft), one
receipt set per system (`<S>-*.md`, `<S>-*.tsv`), and the shared receipts of the tool lanes (`fix5-progress.md`,
`fix6-progress.md`, `rerun.md`, `rerun-progress.md`, `small-systems.md`, `combine-progress.md`, `fix7-progress.md`,
and the more books lane: `more-books-progress.md`, `more-books-receipt.md`, `more-books-left-out.tsv`).

## What the books are, and what they are not

- **Parked data.** Each book is one `.pcc` of the pinned PCGen data (`scripts/pcgen-oracle-pin.env`), written as
  records by `python3 scripts/book_lane.py run --id <id> --pcgen-path <.pcc>` and kept at
  `data/pcgen-systems/<S>/corpus/<id>/` (`system_lane.book_rel`). 195 book folders
  (`git ls-files data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u | wc -l`) in 10 systems
  (`git ls-tree -d --name-only HEAD data/pcgen-systems/ | wc -l`).
- **No rules engine.** Codex has a rules engine for Pathfinder and Starfinder only. No engine, sheet or rules code
  reads these records.
- **Not in any build.** The books are not under `data/corpus`, the folder the app lists and bundles
  (`apps/desktop/src-tauri/tauri.conf.json` resources, `resources/corpus_bundle`, `scripts/verify.sh`,
  `.github/workflows/publish-tester-release.yml`). Nothing in `apps/`, `crates/` outside the lane tools,
  `tauri.conf.json`, `.github/` or `scripts/verify.sh` names `pcgen-systems`:
  `git grep -n pcgen-systems -- apps crates .github scripts/verify.sh` prints nothing (the lane's Rust bin,
  `crates/codex-ingest/src/bin/book_lane_data.rs`, does not name it either: it takes the folder as `--out`).

## The status command

    export PCGEN_REPO_DIR=<pinned pcgen checkout> PCGEN_CORPUS_ROOT=<pinned pcgen checkout>/data
    export PATH=<folder of book_lane_data>:$PATH   # cargo build --locked --release -p codex-ingest --bin book_lane_data
    python3 scripts/system_lane_status.py <S> --branch system/all

writes `<S>-status.md` (one row per `.pcc`) and `<S>-private-repo.tsv`, and prints the totals. The totals
(`grep '^Totals' docs/stc/system-lanes/<S>-status.md`; made by combine lane C5, and again by the more books lane for
35e, 3e, modern, spycraft and 5e with `--branch system/more-books`). "Left out" counts the books the rules no longer
hold that the more books lane left out at the flagged-name gate (`awk -F'\t' 'NR>1{print $1}'
docs/stc/system-lanes/more-books-left-out.tsv | sort -u`): the status tool holds no gate, so it shows them as not
held, with no folder.

| system | `.pcc` | book folders | held | left out | records |
|---|---|---|---|---|---|
| 35e | 142 | 76 | 54 | 6 | 25957 |
| 3e | 86 | 64 | 12 | 4 | 18381 |
| modern | 55 | 42 | 10 | 0 | 12104 |
| deadlands | 5 | 5 | 0 | 0 | 1713 |
| darwins_world_2 | 2 | 2 | 0 | 0 | 1336 |
| sidewinder | 2 | 2 | 0 | 0 | 919 |
| gaslight | 1 | 1 | 0 | 0 | 1907 |
| sagaborn_rpg | 1 | 1 | 0 | 0 | 543 |
| spycraft | 2 | 1 | 0 | 1 | 1296 |
| 5e | 2 | 1 | 0 | 1 | 176 |
| fantasy_craft | 1 | 0 | 1 | 0 | 0 |
| **all** | 299 | 195 | 77 | 12 | 64332 |

Every book folder's check is green or yellow, none red (the `check` column; the totals lines give `check red 0` on
each system). A yellow book has todo lines in its `book.json` (rows no kind enumerates, `.MOD` rows of other books,
and the like); every unit is written or named.

## Decided rulings

- **The name guard and the parked data (operator, 2026-12-26, option A).** The repo's name guard
  (`scripts/name_term_guard.py`) found guarded words on 130 added lines of the parked records, all as PCGen ships
  them (`combine-progress.md` C6). They stay as shipped. Those exact files are allowed by the SHA-256 of their path in
  `scripts/name_term_allowed_path_hashes.txt` (78 files: `grep -c -v '^#' scripts/name_term_allowed_path_hashes.txt`);
  there is no folder rule and no pattern, and the guard stays on for every other file, under `data/pcgen-systems`
  too (`fix7-progress.md` G1).

- **The 'by permission' sentence (operator, 2026-12-26).** Chosen: the sentence is the ordinary open licence
  statement, not a private deal. A `.pcc` line that says the book is printed under the open licences "by permission"
  of the system's publisher, and the ordinary licence sentences beside it in that line, hold no book
  (`book_lane.OPEN_BY_PERMISSION`, `ORDINARY_LICENCE_SENTENCES`). `ISLICENSED:YES`, a private permission mail, a
  use-policy sentence and a needed held book still hold. One book changed state: 35e_shadmar, written
  (`grep '^| 35e_shadmar ' docs/stc/system-lanes/35e-status.md`). Detail and the state of every book the permission
  rule held: `more-books-receipt.md` M1.
- **The 5e universal rules book (operator, 2026-12-26).** Chosen: open content under the licence of the book that
  needs it. A book on the one-entry list `system_lane.LICENCE_FROM_NEEDING_BOOK`, with no licence line, needed by an
  open book, takes that book's licence fields; its `LICENSE.json` `licence_from` says so. 5e_universal_rules is
  written; 5e_system_reference_document_5_0 is no longer held but is left out at the gate (below).
- **Books held only as `pi_review` (operator, 2026-12-26).** Chosen: in, with the flagged name hidden in its own
  record only (name, key, description, file name); a rules word of the system elsewhere stays. A marked name that is
  also a rules word no longer holds a book; `book.json` keeps `license.pi_review` `needed` and
  `license.pi_review_note`. A `LICENSE:` line that claims names still holds. Of the 16: spycraft_book written; 11
  left out at the gate; 4 still held by a second reason (35e_itck, 3e_hallowedmight and modern_moderndispatch075 by
  their own permission sentence, 35e_forgedmagic by a needed `ISLICENSED:YES` book) (`more-books-receipt.md` M3).

## Open operator questions

1. **Book folders and names other books flag (more books lane, 2026-12-26).** The flagged-name check
   (`protected_names` and `hits` of `scripts/tests/test_system_lane_no_protected_names.py`) was made for the tool
   files; run over book folders it finds names that some other book of the 11 systems marks `NAMEISPI:YES` and that
   a book ships unflagged. It hit 12 of the 15 books the three rulings let in, so they are left out
   (`more-books-left-out.tsv`): 35e_dragons, 35e_evil, 35e_gods, 35e_undead, 35e_questionloyalty, 35e_midnight35,
   3e_dragons, 3e_evil, 3e_gods, 3e_undead, spycraft_shadowforce_archer, 5e_system_reference_document_5_0. Over the
   192 parked folders of `origin/develop` the same check hits 94 folders (`more-books-progress.md`). The question:
   may a book folder hold a name that only another book flags (ruling R1 reads it as unflagged), or must the check
   be 0 over every new folder? The SRD 5 book also has name guard hits (101 lines and 22 file names), so it stays
   out either way until that guard is ruled on for it.
2. **The private-deal books and their lists.** A `.pcc` with `ISLICENSED:YES` or a permission or use-policy sentence,
   or one that needs such a book, is for a private repo (operator ruling R4); none of them is written here. The lists:
   `<S>-private-repo.tsv` (`for S in 35e 3e modern fantasy_craft; do awk 'NR>3' docs/stc/system-lanes/$S-private-repo.tsv | wc -l; done`):
   35e 49, 3e 9, modern 10, fantasy_craft 1, 69 rows; the 7 other systems 0 (35e_shadmar left the list by the
   by-permission ruling). The operator decides where they go.
## Small defects (fixed by the more books lane, 2026-12-26)

The two defects this section listed, and a third, are fixed in the tools (test first, `SmallDefectsM5`) and the
touched books made again (`more-books-receipt.md` M5):

1. **Two 3e elf races filed as monsters.** Rule `d20`: a Humanoid row with `STARTFEATS:` and a `TEMPLATE:CHOOSE:` is
   a race. 3e_seafarers and 3e_srdmonsters each moved one record to `race_generic/`. The command of the defect now
   prints nothing
   (`python3 -c 'import json,glob;[print(p) for p in glob.glob("data/pcgen-systems/3e/corpus/*/monster_generic/*.json") if "elf" in json.load(open(p))["data"]["name"].lower() and not any(t["key"] in ("MONSTERCLASS","FAVCLASS","LEVELADJUSTMENT") for t in json.load(open(p))["data"]["raw_tokens"])]'`).
2. **One Section 15 entry not taken from the text file, in 35e_curses and in 35e_sherwood.** The PCGen data team's
   conversion line is an entry though it names no year or prints it with five digits (`system_lane.S15_CONVERSION`);
   each `LICENSE.json` `section_15` gained that line.
3. **Race `.MOD` rows not filed with their target.** A RACE `.MOD` row of another book's monster is filed in
   `monster_mod/` (`book_lane.race_mod_kind`): modern_pulpfantasy 19 records, 35e_murchadslegacy_campaign 1
   (`ls data/pcgen-systems/modern/corpus/modern_pulpfantasy/monster_mod | wc -l`).
