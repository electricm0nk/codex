# System lanes: the parked books of the PCGen game systems other than Pathfinder and Starfinder

This folder is the record of the system lanes: the lane tools run on the PCGen data of 11 game systems
(`python3 -c 'import sys;sys.path.insert(0,"scripts");import system_lane as S;print(sorted(S.SYSTEMS))'`:
35e, 3e, 5e, darwins_world_2, deadlands, fantasy_craft, gaslight, modern, sagaborn_rpg, sidewinder, spycraft), one
receipt set per system (`<S>-*.md`, `<S>-*.tsv`), and the shared receipts of the tool lanes (`fix5-progress.md`,
`fix6-progress.md`, `rerun.md`, `rerun-progress.md`, `small-systems.md`, `combine-progress.md`).

## What the books are, and what they are not

- **Parked data.** Each book is one `.pcc` of the pinned PCGen data (`scripts/pcgen-oracle-pin.env`), written as
  records by `python3 scripts/book_lane.py run --id <id> --pcgen-path <.pcc>` and kept at
  `data/pcgen-systems/<S>/corpus/<id>/` (`system_lane.book_rel`). 192 book folders
  (`git ls-files data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u | wc -l`) in 8 systems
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

writes `<S>-status.md` (one row per `.pcc`) and `<S>-private-repo.tsv`, and prints the totals. Run for the 11
systems on this branch (combine lane C5), the totals (`grep '^Totals' docs/stc/system-lanes/<S>-status.md`):

| system | `.pcc` | book folders | held | records |
|---|---|---|---|---|
| 35e | 142 | 75 | 61 | 25932 |
| 3e | 86 | 64 | 16 | 18381 |
| modern | 55 | 42 | 10 | 12104 |
| deadlands | 5 | 5 | 0 | 1713 |
| darwins_world_2 | 2 | 2 | 0 | 1336 |
| sidewinder | 2 | 2 | 0 | 919 |
| gaslight | 1 | 1 | 0 | 1907 |
| sagaborn_rpg | 1 | 1 | 0 | 543 |
| spycraft | 2 | 0 | 2 | 0 |
| 5e | 2 | 0 | 2 | 0 |
| fantasy_craft | 1 | 0 | 1 | 0 |
| **all** | 299 | 192 | 92 | 62835 |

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

## Open operator questions

1. **5e `universal_rules` licence.** `5e/wizards_of_the_coast/universal_rules/_universal_rules.pcc` has no licence
   line at all, so it is held as not open content, and `5e_system_reference_document_5_0` is held because it needs
   it (`grep '^| 5e_' docs/stc/system-lanes/5e-status.md`). The facts are in `5e-rerun.md` §"The `universal_rules`
   book, for the operator". Both stay held until the operator rules.
2. **Books held only as `pi_review`.** 16 books are held with `pi_review needed` as their first reason: a name the
   source flags is also a rules word of the system, so it is hidden only in its own record's name, key, description
   and file name, and an operator reads it before the book is written
   (`for S in 35e 3e modern spycraft; do grep '^| [a-z0-9_]* | [a-z0-9_]*/' docs/stc/system-lanes/$S-status.md | awk -F'|' '$13 ~ /^ pi_review needed/ {print $2}'; done`):
   35e 8 (35e_dragons, 35e_evil, 35e_gods, 35e_undead, 35e_questionloyalty, 35e_midnight35, 35e_itck,
   35e_forgedmagic), 3e 5 (3e_dragons, 3e_evil, 3e_gods, 3e_undead, 3e_hallowedmight), modern 1
   (modern_moderndispatch075), spycraft 2 (spycraft_book, and spycraft_shadowforce_archer, which also needs
   spycraft_book).
3. **The private-deal books and their lists.** A `.pcc` with `ISLICENSED:YES` or a permission or use-policy sentence,
   or one that needs such a book, is for a private repo (operator ruling R4); none of them is written here. The lists:
   `<S>-private-repo.tsv` (`for S in 35e 3e modern fantasy_craft; do awk 'NR>3' docs/stc/system-lanes/$S-private-repo.tsv | wc -l; done`):
   35e 50, 3e 9, modern 10, fantasy_craft 1, 70 rows; the 7 other systems 0. The operator decides where they go.
4. **The 'by permission' sentence of 35e_shadmar.** `35e/nitehawk_interactive/shadmar/shadmar.pcc` line 29
   (`sed -n 29p "$PCGEN_CORPUS_ROOT/35e/nitehawk_interactive/shadmar/shadmar.pcc"`) is an `INFOTEXT:` line that says
   the book is printed under the OGL, the d20 licence and the SRD "by permission from Wizards of the Coast"; the
   permission rule holds the book (`grep '^| 35e_shadmar ' docs/stc/system-lanes/35e-status.md`). Two books of the
   same publisher are written and committed, 35e_adventurershandbook and 35e_book_2_outcastia_players_guide
   (`grep 'nitehawk' docs/stc/system-lanes/35e-status.md`: folder on the branch `yes`, 661 and 1793 records). The
   question: is that sentence a private deal (the book stays held) or the ordinary OGL and d20 statement (the book is
   written like its two siblings)?

## Two small defects left

1. **Two 3e elf races filed as monsters.** Two RACE rows with a `CR:` and no `MONSTERCLASS:`, `FAVCLASS:` or
   `LEVELADJUSTMENT:` are monsters by the `d20` race rule (`system_lane.SYSTEMS["3e"]["race_rule"]`,
   `fix6-progress.md` G3) though they are elf player races: 3e_seafarers, its races file line 6, and 3e_srdmonsters,
   its races file line 34
   (`python3 -c 'import json,glob;[print(p) for p in glob.glob("data/pcgen-systems/3e/corpus/*/monster_generic/*.json") if "elf" in json.load(open(p))["data"]["name"].lower() and not any(t["key"] in ("MONSTERCLASS","FAVCLASS","LEVELADJUSTMENT") for t in json.load(open(p))["data"]["raw_tokens"])]'`:
   2 paths). Each is one record in `monster_generic/` that belongs in `race_generic/`.
2. **One Section 15 entry not taken from the text file, in 35e_curses and in 35e_sherwood.** The last entry of the
   book folder's OGL text file (the PCGen data team's conversion line) is not in `LICENSE.json` `section_15`: the
   rule (`system_lane.text_section_15`) stops at the first entry that names no year; in 35e_curses the line names
   none, in 35e_sherwood its year is printed as a five-digit number. Derived by comparing each non-blank line after
   the `15 COPYRIGHT NOTICE` heading with the joined `section_15` (letters and digits only): 1 line missing in each
   (35e_curses 3 lines, 35e_sherwood 33 lines; scratch check of combine lane C5, recorded in `combine-progress.md`).
