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
  `data/pcgen-systems/<S>/corpus/<id>/` (`system_lane.book_rel`). 207 book folders
  (`git ls-files data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u | wc -l`) in 10 systems
  (`git ls-tree -d --name-only HEAD data/pcgen-systems/ | wc -l`).

- **Names the fifth edition rules book keeps.** The `OGL.txt` beside the source `.pcc` of
  `5e_system_reference_document_5_0` holds a Product Identity designation. `LICENSE.json` of that book does not copy
  that list, because the list is made of brand names (operator rule of 2026-12-05). The source data flags no name
  (`NAMEISPI`, `DESCISPI`: none), so by operator ruling R1 the records stay as PCGen ships them. Read the list in the
  pinned PCGen data (`scripts/pcgen-oracle-pin.env`).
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
(`grep '^Totals' docs/stc/system-lanes/<S>-status.md`; made by combine lane C5, again by the more books lane for
modern with `--branch system/more-books`, and by its part 2 for 35e, 3e, spycraft, 5e and darwins_world_2). "Left
out" counts the books no hold rule holds that the lane keeps out, each with its reason in the status table's
`left out` column (`system_lane_status.left_out`, read from `more-books-left-out.tsv`:
`awk -F'\t' 'NR>1 && $2!="-"{print $1}' docs/stc/system-lanes/more-books-left-out.tsv | sort -u`: none since
2026-12-27; a row whose reason is `-` is a book written later, its column `written` says when); the status files made
before part 2 have no such column, and that file lists no book of their systems. The all row: `for S in 35e 3e
modern deadlands darwins_world_2 sidewinder gaslight sagaborn_rpg spycraft 5e fantasy_craft; do grep '^Totals'
docs/stc/system-lanes/$S-status.md; done | awk '{for(i=1;i<=NF;i++){if($i=="pcc")p+=$(i+1); if($i=="branch")f+=$(i+1); if($i=="held")h+=$(i+1); if($i=="out")l+=$(i+1); if($i=="records")r+=$(i+1)}} END{print p,f,h,l,r}'`.

| system | `.pcc` | book folders | held | left out | records |
|---|---|---|---|---|---|
| 35e | 142 | 82 | 54 | 0 | 28948 |
| 3e | 86 | 68 | 12 | 0 | 19266 |
| modern | 55 | 42 | 10 | 0 | 12104 |
| deadlands | 5 | 5 | 0 | 0 | 1713 |
| darwins_world_2 | 2 | 2 | 0 | 0 | 1336 |
| sidewinder | 2 | 2 | 0 | 0 | 919 |
| gaslight | 1 | 1 | 0 | 0 | 1907 |
| sagaborn_rpg | 1 | 1 | 0 | 0 | 543 |
| spycraft | 2 | 2 | 0 | 0 | 1640 |
| 5e | 2 | 2 | 0 | 0 | 3347 |
| fantasy_craft | 1 | 0 | 1 | 0 | 0 |
| **all** | 299 | 207 | 77 | 0 | 71723 |

Every book folder's check is green or yellow, none red (the `check` column; the totals lines give `check red 0` on
each system). A yellow book has todo lines in its `book.json` (rows no kind enumerates, `.MOD` rows of other books,
and the like); every unit is written or named.

## Decided rulings

- **The name guard and the parked data (operator, 2026-12-26, option A).** The repo's name guard
  (`scripts/name_term_guard.py`) found guarded words on 130 added lines of the parked records, all as PCGen ships
  them (`combine-progress.md` C6). They stay as shipped. Those exact files are allowed by the SHA-256 of their path in
  `scripts/name_term_allowed_path_hashes.txt` (78 files under this ruling, 102 in all with the ruling of 2026-12-27 below:
  `grep -c -v '^#' scripts/name_term_allowed_path_hashes.txt`);
  there is no folder rule and no pattern, and the guard stays on for every other file, under `data/pcgen-systems`
  too (`fix7-progress.md` G1).

- **The fifth edition rules book's name guard hits (operator, 2026-12-27, option A; settles the former open
  question 1).** Chosen: 5e_system_reference_document_5_0 comes in as shipped. Its exact files that hold guard hashes
  8d239f1b or b751bfb6 (ordinary words of the rules, no product or company name) are allowed by the SHA-256 of their
  path in `scripts/name_term_allowed_path_hashes.txt`, under a comment line with this ruling: 24 files, 22 of them
  also by name (`awk '/^#.*2026-12-27/{f=1;next} /^#/{f=0} f' scripts/name_term_allowed_path_hashes.txt | wc -l`).
  No folder rule and no pattern. The book gate gives 0 hits (`python3 scripts/book_lane.py gate --id
  5e_system_reference_document_5_0`). Detail: `5e-rules-book-progress.md`.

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
  written; 5e_system_reference_document_5_0 is no longer held and is written under the ruling of 2026-12-27 below.
- **Books held only as `pi_review` (operator, 2026-12-26).** Chosen: in, with the flagged name hidden in its own
  record only (name, key, description, file name); a rules word of the system elsewhere stays. A marked name that is
  also a rules word no longer holds a book; `book.json` keeps `license.pi_review` `needed` and
  `license.pi_review_note`. A `LICENSE:` line that claims names still holds. Of the 16: spycraft_book written; 11
  left out at the gate of part 1, written in part 2 under the ruling below; 4 still held by a second reason (35e_itck, 3e_hallowedmight and modern_moderndispatch075 by
  their own permission sentence, 35e_forgedmagic by a needed `ISLICENSED:YES` book) (`more-books-receipt.md` M3).

- **Names another book flags (operator ruling R1, 2026-12-25; settles the former open question 1).** Word for
  word: "if the names were already in pcgen, then we should assume it's ok." A name a book ships unflagged is kept
  in that book, also when some other book flags the same word; only the names the book's own files flag are hidden,
  in their own record (name, key, description, file name). The flagged-name check of part 1 (`protected_names` and
  `hits` of `scripts/tests/test_system_lane_no_protected_names.py`) is no gate for book folders; it stays a gate for
  tool files, tests, docs and receipts. The book gate is `python3 scripts/book_lane.py gate --id <id>`
  (`book_lane.own_flag_gate`). The 11 books it had left out are written (`more-books-progress.md` Part 2, P2).

## Open operator questions

1. **The private-deal books and their lists.** A `.pcc` with `ISLICENSED:YES` or a permission or use-policy sentence,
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

Fixed by part 2 (test first; `more-books-progress.md` Part 2):

4. **Flagged rules words in clear text in `book.json`.** `license.pi_rules_words` is now `pi_rules_words_count` and
   `pi_rules_word_hashes` (`book_lane.name_hash`); the todo entry gives the hashes (P3).
5. **A Mac Roman apostrophe read as Windows-1252, and a designation not carried.** `system_lane.decode` reads a file
   whose only high bytes are Mac Roman dashes and quotes as Mac Roman; 35e_shadmar's `LICENSE.json` carries its
   Product Identity designation in `notice`, its own flagged names hidden; 35e_shadmar and
   darwins_world_2_dw2_terrors have the apostrophe right (P4).
6. **The COPYRIGHT todo of 5e_universal_rules named its own `.pcc`.** It names the `.pcc` that supplies the licence
   (P5).
