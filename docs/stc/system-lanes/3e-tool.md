# System lane receipt: 3e (parked branch `system/3e`, not for merge)

Branch `system/3e` from `origin/tranche-50` (no pull request). Pinned oracle: PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). Every command below assumes
`export PCGEN_REPO_DIR=<pcgen checkout> PCGEN_CORPUS_ROOT=<pcgen checkout>/data` and `book_lane_data` on PATH (built
with `RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build --locked --release -p codex-ingest --bin book_lane_data`).
No held or protected name is written in this file (the repo is public).

## Steps

- Step A done: `98b7ecc468` (tools of `system/35e` `58c2e6247e`, files only; 13 files, no hand merge).
- B1 done: `05ba3ebbd6`, test `test_system_lane.py::System3e` (3e is a system of the tools).
- B2 done, no tool change: trial and row-by-row counts below (0 silent rows).
- B3 done: `03e236642b`, test `test_system_lane.py::SrdPiTerms` (one SRD Product Identity term file, redactor and
  gate read it for every system book; the box has the SRD 5.0 list only, 2 terms from memory).
- B4 done: `fd7be71559`, test `test_system_lane.py::UnmarkedNamesHold` (hold rule `many unmarked names (<count>)`,
  threshold over 1).
- Step P done: `61afb756b2` (`3e_srdbasic`), `b6b07ee61a` (`3e_slayerstroglodytes`), `55083ced16`
  (`3e_slayerscent`), `e79fa432a1` (`3e_ogc_renamer`); receipt `8f06d9bad7`.
- Step W done: W1 6 books committed (`980234bfe3` to `959fc32984`), W2 status file `5d46e66c28` (one, at the end:
  6 commits, fewer than 20), W3 checks below. Receipt: this commit.

## Step A

- A1: `git checkout -b system/3e origin/tranche-50`.
- A2: `git diff --name-only origin/tranche-50...origin/system/35e -- scripts crates docs/testing` lists 13 files (as
  the prompt expected). `git diff --name-only $(git merge-base origin/tranche-50 origin/system/35e) origin/tranche-50
  -- <those 13>` prints nothing: no hand merge. Files taken with `git checkout origin/system/35e -- <the 13>` at
  `58c2e6247e`.
- Tests: `python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py -q`
  107 passed (with `book_lane_data` on PATH); `cargo test --locked --release -p codex-ingest --test
  book_lane_data_writes_only_its_folder` 2 passed; `python3 scripts/test_inventory.py check` `ok: 1452 units = 1452
  inventory rows`; `python3 scripts/book_inventory_producer.py --check --out docs/work-inventory.pathfinder-1e-added.json`
  `OK ... books=23`.

## Step B

- B1 done. `grep -n "35e" scripts/*.py` (the 7 tool files): the only system-specific entry is
  `system_lane.SYSTEMS`; the rules-word list and the `.COPY=` base read `SYSTEMS[system]["core"]`, the game mode
  `SYSTEMS[system]["game_mode"]`, the id is `<system>_...` (`system_lane.book_id`), the status and hand-list files
  are `docs/stc/system-lanes/<system>-status.md` / `<system>-holds.tsv` (`system_lane_status.main`,
  `book_lane.holds_file`). Added `"3e": {"game_mode": "3e", "core": "3e/wizards_of_the_coast/srd"}` (the 3.0 SRD:
  `srdbasic`, `srdadvanced`, `srdmonsters`, `srdpsionics` and the campaign `.pcc` files above them; the folder
  `3e/wizards_of_the_coast/monster_manual_2` is not SRD and not in `core`). Test
  `scripts/tests/test_system_lane.py::System3e` (2; red first: `KeyError: '3e'` and `in_game_mode` False). A first
  assertion of mine (`evocation` a rules word) was wrong: 3e spells carry the school in `SCHOOL:`, not `TYPE:`;
  changed to `humanoid`. 35e results unchanged: `python3 -m pytest scripts/tests/test_system_lane.py
  scripts/tests/test_system_records.py scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py
  scripts/tests/test_book_inventory_producer.py -q` 109 passed (107 before + 2); Pathfinder producer `--check`
  `OK ... books=23`.
- B2 done, no tool change. `python3 scripts/system_lane_trial.py 3e --out <scratch dir outside the repo> --keep`
  at `05ba3ebbd6`, 2 min 13 s (`time`): `totals: books 77; green 1; yellow 64; red 12; pcgen 20097; held 20097; not
  written 0; todo 246; records 22605`. Every red book is red only for a hold (`awk -F'\t' '$2=="red" && $8 !~
  /^held: /' <trial log> | wc -l` 0). Tags of 3e (`cat $(find "$PCGEN_CORPUS_ROOT/3e" -name '*.pcc') | grep -v '^#' |
  grep -oE '^[A-Z]+:' | sort | uniq -c`): every file tag is one the tools read (the 3e data uses the same tags as
  35e: `ABILITY`, `EQUIPMENT`, `SPELL`, ...; no old `FEAT:` file tag) or one of the not-ingested kinds. Row by row:
  `python3 -I silent2.py <scratch dir>` (fix lane 2's script, verbatim from `35e-fix.md`/`35e-fix2.md`): `rows
  30537; books 77; silent rows 0 in 0 book(s)`; the files `silent2.py` skips (KIT, ABILITYCATEGORY, ... the
  not-ingested kinds) by `python3 -I silent_ni.py <scratch dir>` (appendix; imports no tool module): `not-ingested
  files 147; rows 7803; files whose book.json count differs or is missing 0`. Each such kind is a counted todo line
  of `book.json` (`N row(s) of N <TAG> file(s) not ingested ...`). So 0 silent rows.
- B3 done. **No d20 SRD 3.0 / 3.5 legal text on the box**: `grep -rli "product identity" "$PCGEN_REPO_DIR"
  --include='*.txt' --include='*.html' --include='*.htm'` finds the installer licence, Pathfinder and 3e/35e
  third-party OGL files, and `5e/wizards_of_the_coast/srd5/OGL.txt`, whose lines 14 to 39 are the SRD 5.0 list of
  Product Identity. The terms are taken from that list (its monster names and its plane and place names), plus 2
  terms of the reviewer's list that it lacks, **from memory, for the operator to check** (with their plurals; the
  file's header names them). One data file `scripts/srd_pi_terms.txt`, 56 terms (`grep -vc '^#\|^$'
  scripts/srd_pi_terms.txt`); `system_records.srd_pi_terms` reads it and `split_pi` adds every term to the names
  redacted everywhere for every system book (rules word or not), so the run (names, descriptions, tokens, file
  names, `book.json`, Section 15) and the gate (`pi_gate`) read them. `book.json` `license.pi_names` counts the
  book's own names only, `license.srd_pi_terms` the terms. **Decision**: trademarks and book titles of the list
  are not terms (they stand in Section 15 lines and source names, which the OGL asks for verbatim), nor plane words
  that are ordinary English alone; one term of the SRD 5.0 list was dropped after the trial: an SRD 3e spell name
  holds it as an ordinary word (`grep -n` the file's header line 11). Tests
  `scripts/tests/test_system_lane.py::SrdPiTerms` (2; red first: `module 'system_records' has no attribute
  'srd_pi_terms'` and `'<a term>' not found in []`). Reach over the trial folders before the change (`python3 -I
  b3reach.py <scratch dir>/data/corpus`, appendix): `records with a term 12 in 8 book(s); distinct terms hit 7`
  (3 of the 8 are SRD books: an SRD skill, an SRD poison and an SRD psionic power name or describe a term).
  Tests: `python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py -q`
  111 passed; Pathfinder producer `--check` `OK ... books=23`; `python3 scripts/test_inventory.py check` `ok: 1452
  units = 1452 inventory rows` (no test file added).
- B4 done. The hold rules of 35e are kept as they are (`book_lane._own_hold_rules`, `hold_rules`: the needs rule
  carries every own rule to the books that need the book). New own rule (kind `pi`): `system_records.unmarked_names`
  is the sorted list of distinct capitalised words (3 letters or more, lowercased, a possessive `'s` off) of the
  book's own object rows' names and `DESC:` values that are in no row of the system's SRD books (case ignored,
  `system_records.srd_words`) and in no name of the book's PI list (`split_pi`, so marked names and the B3 terms are
  not counted); an SRD book has none. A book with more than `book_lane.UNMARKED_NAMES_OVER` = 1 is held, reason
  `many unmarked names (<count>)` (the words are not written). **English word list: none on the box**
  (`ls /usr/share/dict`: absent; `find / -xdev \( -name words -o -name american-english -o -name '*.dic' -o -name
  'en_US*' \) -type f` finds a LibreOffice technical wordbook and locale files only), so the SRD rows' own words
  stand for it (every word of the SRD rows, which holds the SRD's lowercase words). Test
  `scripts/tests/test_system_lane.py::UnmarkedNamesHold` (2: the count and the hold, the needs rule, an SRD book not
  held, a plain book with one such word not held; red first: `module 'system_records' has no attribute
  'unmarked_names'`; and with no SRD rows nothing is counted, red first with 5 words, added when the older
  fixtures, which have no SRD folder, were held by it).
  **Threshold from the 35e data** (scratch, the 35e branch not touched): `python3 -I b4count.py 35e` (appendix) gives
  the 12 books fix lane 4 step 0 took off (named in `35e-fix4.md` step 0) the counts 0, 2, 2, 3, 4, 20, 27, 30, 74,
  108, 184, 358; the book at 0 is held through its need (the rule holds the book it needs). So only "over 1" holds
  all 12: `python3 -I b4hold35.py <empty scratch repo>` (appendix): `twelve held by B4 12 of 12; committed 35e books
  B4 would also hold 50 of 62` (49 of the 56 third-party committed books by their own count, `awk` over the
  `b4count.py` output; the 6 SRD books are never held by it). A variant that also drops words the book writes in
  lowercase anywhere was tried and gave the same picture (48 of 56 at "over 3"; one of the 12 then counts 1).
  **Decision**: the threshold is 1, as the brief's own test fixes it; the rule is blunt (it reads every capitalised
  non-SRD word, ordinary English ones too, since no word list exists) and holds most third-party books. On 3e:
  `python3 -I b4count.py 3e | awk '{n++; if($2>1)k++} END{print n,k}'`: 79 books, 69 over 1.
  Tests: the five unit test files above, 113 passed; Pathfinder producer `--check` `OK ... books=23`.

## Step P

**Decision (second book)**: after B4 only 6 third-party 3e books are held by no rule (`python3 -c` over
`system_lane.system_pccs(c, "3e")` with `book_lane.hold_reason(c, p, ".") is None`, books of the 3e game mode
outside the SRD folder): none has classes, spells and `.MOD` rows together. So three small books stand for the
second: `3e_slayerstroglodytes` (spells and a deity; its CLASS file holds only comments: `grep -vc '^#\|^\s*$'` 1,
the `SOURCELONG:` line), `3e_slayerscent` (a class and a race), `3e_ogc_renamer` (15 own `.MOD` rows). Each:
`python3 scripts/book_lane.py needs <pcc>`, `run --id <id> --pcgen-path <pcc>`, `check --id <id>`.

Way 1 is the tool (`book.json` `kinds` pcgen and held, and `find <folder>/<kind> -name '*.json' | wc -l`); way 2 is
`python3 -I count3.py <pcc> data/corpus/<id>` (fix lane 1's script, verbatim in `35e-fix.md`; it imports no tool
module) and `python3 -I crosstab.py <pcc> data/corpus/<id>` (appendix: records by folder and by the `.pcc` tag of
their source file, read from the `.pcc`).

- `3e_srdbasic` (`3e/wizards_of_the_coast/srd/basics/srdbasic.pcc`): `needs`: itself (lane) and the homebrew
  conversion include (excluded). Check yellow, 12 todo lines (11 not-ingested kinds and the homebrew need). Tool:
  ability 584, class 42, class_feature 103, companion 43, deity 1, domain 22, equipment 466, equipment_modifier
  186, feat 85, language 25, monster 59, monster_ability 13, race 7, race_trait 49, skill 102, spell 553,
  template 176; total 2516; pcgen = held = files for every kind; `rows.mod_rows_merged` 187, `mod_rows_as_records`
  0, `mod_rows_not_merged` 0. count3: ABILITY 848 candidate rows + 29 of 57 Internal rows cited, CLASS 42, DEITY
  1, DOMAIN 22, EQUIPMENT 466, EQUIPMOD 186, LANGUAGE 25, RACE 66, SKILL 102, SPELL 553, TEMPLATE 176; `records:
  2516 candidate rows: 2487 internal rows cited: 29`, 0 candidate rows with no record, 0 records citing no
  candidate row, own `.MOD` rows 187, all naming an own key. By tag (crosstab): ABILITY 877 = ability 584 +
  class_feature 103 + companion 43 + feat 85 + monster_ability 13 + race_trait 49; RACE 66 = monster 59 + race 7;
  every other tag equals its one kind. **Agree, no gap.** The 28 Internal rows not cited are named in
  `rows.not_units` (4 reasons).
- `3e_slayerstroglodytes`: no need; check yellow (1 todo: third-party COPYRIGHT lines); deity 1, spell 2; count3
  DEITY 1, SPELL 2, 0 and 0. Agree. Its deity record is renamed by the kind rule (K1), and its name is in no file of
  the folder (`grep -rli <the name> data/corpus/3e_slayerstroglodytes | wc -l` 0).
- `3e_slayerscent`: no need; check yellow (2 todo); class 1, race 1; count3 CLASS 1, RACE 1. Agree.
- `3e_ogc_renamer` (PCGen's own data team book): no need; check yellow (1 todo); 15 `equipment_modifier_mod/`
  records, `rows.mod_rows_as_records` 15; count3: 0 candidate rows, own `.MOD` rows 15, "records citing no
  candidate row: 15", each a `.MOD` row: the named gap (count3 counts a `.MOD` row as no candidate; the tool writes
  an own `.MOD` row of a key no own row declares as a `<kind>_mod/` record, G7). Agree.
- By eye, `python3 -I eye.py data/corpus/<id> 5` (appendix): 5 records of each of the 17 kind folders of
  `3e_srdbasic` (85) and every record of the other three (20), name and description against the source row: all
  match (names as written in the row, e.g. a leading `|` kept in one equipment modifier name; a deity row renamed
  by K1; `.MOD` records carry `mod_of` and the row's tokens).

## Step W

- W1. Driver `python3 -I w3e.py <log.tsv>` (appendix: `w.py` of `35e-fix2.md` adapted; the hold rules are the
  tool's, `book_lane.hold_reason`, plus `w.py`'s own check that the id holds no marked name), one process, at
  `8f06d9bad7`. `python3 scripts/system_lane_status.py 3e --todo` listed 6 books (it leaves held and done books
  out). Result (`cut -f2 <log.tsv> | sort | uniq -c`): 6 committed, all yellow, one commit and one push each:
  `3e_thievesintheforest` `980234bfe3`, `3e_slayersgnoll` `a7ed4ae055`, `3e_slayershobgob` `f55cb2841e`,
  `3e_srdadvanced` `92fe295462`, `3e_srdmonsters` `44835a38f1`, `3e_srdpsionics` `959fc32984`; 0 held at run time, 0
  red. The 71 held `.pcc` were not run (no folder of theirs was written in the repo).
- W2. `python3 scripts/system_lane_status.py 3e` by the driver at the end, commit `5d46e66c28`. Totals line:
  `pcc 86; books 77 (open 77); campaigns 7; homebrew 0; other game mode 2; folders on branch 10; done 10; held 71;
  check green 0; check yellow 10; check red 0; records 5051`.
- W3, over the 10 committed folders, at `5d46e66c28` (each line: the command, then what it printed):
  - 0 silent rows: `python3 -I silent2.py . <the 10 ids>`: `rows 6810; books 10; silent rows 0 in 0 book(s)`;
    `python3 -I silent_ni.py . 3e_`: `not-ingested files 33; rows 5406; files whose book.json count differs or is
    missing 0`.
  - `.MOD` rows and self entries: `python3 -I h4acc_3e.py data/corpus` (fix lane 3's `h4acc.py`, prefix `3e_`):
    `records 5051; outside *_mod with a .MOD source row 0; with a self entry in data.mods 0`.
  - `.COPY=` bases: `python3 -I copybase.py` (appendix): `records with copy_of 0; base outside loaded/need/SRD files
    0; base found nowhere 0` — the 10 books hold no own `.COPY=` row (a `python3 -c` count over their own files: 0),
    so this check is empty on the branch; over the trial folders (`python3 -I copybase_dir.py <scratch>/data/corpus`)
    `records with copy_of 9; base outside ... 0; base found nowhere 0`.
  - Product Identity: `python3 -I r4_3e.py` (fix lane 3's `r4.py`, 35e -> 3e): `committed books 10; marked names
    screened (strong, sum over books) 561; books with a hit by the independent scan 0; books with a gate hit 0` (561
    = 10 x the 56 B3 terms + 1 marked or kind-rule name: the strong list holds the B3 terms, own marks and needs'
    marks); `python3 -I r3_3e.py` (fix lane 4's `r3.py`, 35e -> 3e): `committed books 10; names of own redacted
    records (not rules words) 1; rules-word names left out 1; hits in record strings or file names 0; committed
    books with a hold reason 0; books with a kind-rule (deity) redacted record 2`; B3 terms by a third matcher,
    `python3 -I b3reach.py data/corpus` (appendix) restricted to `3e_*` folders: 0 records.
  - Holds: `r3_3e.py` and `r4_3e.py`: `committed books with a hold reason 0`.
  - Status file: `r3_3e.py`: `status rows 86; column counts [12]; committed books whose row disagrees 0; rows saying
    folder yes with no folder 0`; `r4_3e.py` the same.
  - Only JSON: `find data/corpus/3e_* -type f ! -name '*.json' | wc -l` 0 (of 5071 files); `git ls-files
    'data/corpus/3e_*' | awk '!/\.json$/' | wc -l` 0.

## Trial totals

- Before B3 and B4 (`05ba3ebbd6`): `totals: books 77; green 1; yellow 64; red 12; pcgen 20097; held 20097; not
  written 0; todo 246; records 22605`.
- At the end (`5d46e66c28`, `python3 scripts/system_lane_trial.py 3e --out <scratch> --keep`, 2 min 29 s):
  `totals: books 77; green 0; yellow 10; red 67; pcgen 20097; held 20097; not written 0; todo 246; records 22605`;
  every red book is red only for a hold (`awk -F'\t' '$2=="red" && $8 !~ /^held: /' <log> | wc -l` 0); `silent2.py`
  `rows 30537; books 77; silent rows 0 in 0 book(s)`; `silent_ni.py` `not-ingested files 147; rows 7803; ... 0`;
  `h4acc_3e.py` `records 22605; outside *_mod with a .MOD source row 0; with a self entry in data.mods 0`. The one
  green book of the first trial is held by B4 now.

## The books

`python3 -I rulecount3e.py` (appendix; by the tool, `book_lane.hold_rules` over every `.pcc` of 3e): `held .pcc 71`.
Status rows (`python3 -I holdcount.py`, appendix): 86 = 10 books committed + 67 books held + 2 other game mode (held)
+ 7 campaigns (2 held through a need, 5 not a lane book). Committed 10, held 67 books (71 `.pcc` with the 2 other
game mode and 2 campaigns), red 0.

Held `.pcc` per rule (a `.pcc` counts under each rule that holds it): many unmarked names 69; needs a held book 15;
pi_review needed 10; permission or policy sentence 7; ISLICENSED:YES 6; game mode 3. Held by the B4 rule alone (no
other own rule, no held need): 48. Hand list lines: 0 (`3e-holds.tsv` is not written: no book was taken off by hand).

## What is not covered (AGENTS.md rule 7)

- **B4 is a blunt screen, not a reading.** It counts every capitalised word of names and DESC values that no SRD row
  holds; with no English word list on the box, ordinary English words that the SRD lacks count too. It holds 69 of
  79 3e book `.pcc` by their own count (48 by it alone) and would hold 50 of the 62 committed 35e books. It reads
  names and DESC values only: a setting name in another token (a `FACT`, a `TYPE`, a `PRE...`) is not counted; a
  name written in lowercase is not counted; at most 1 unmarked word passes in a committed book.
- **B3 terms**: the list is the SRD 5.0 legal text's (the d20 SRD 3.0 / 3.5 legal text is not on the box) plus 2
  monster terms from memory; plural forms are listed by hand (only those written in the file); matching is whole
  words, so a term glued to another word (no break) is not found. Trademarks and book titles of the legal text are
  not terms.
- **The 10 committed books** are small or SRD: 4 SRD books (5020 of 5051 records:
  `find data/corpus/3e_srd* -name '*.json' ! -name book.json ! -name LICENSE.json | wc -l`), 5 Mongoose / Atlas
  books with 1 to 6 records (16 in all), and PCGen's own renamer (15). No committed book has a `.COPY=` row, so the `.COPY=` base
  check is proven only over the trial folders (9 records).
- **SRD records that hold a B3 term** (3, below) are redacted in the committed SRD books; the gate and the redactor
  read the same list, so a term missing from the list is screened by neither.
- **Tool tests**: unit tests of the changed files only (`test_system_lane.py`, `test_system_records.py`,
  `test_book_lane.py`, `test_system_lane_trial.py`, `test_book_inventory_producer.py`: 113 passed at `fd7be71559`);
  Pathfinder by `book_inventory_producer.py --check` (`OK ... books=23`) and its tests; no Starfinder or Pathfinder
  run end to end (every change sits behind a system-book path: `split_pi`, `unmarked_names`, `own_hold_rules`).
- Everything fix lane 4 lists as not covered for 35e holds for 3e too (deity rows only as a kind rule, K3's split,
  `authorized` only in `INFOTEXT:`/`LICENSE:`).

## Todo

1. **67 books held** (status file; `python3 -I holdcount.py`): they stay off the branch until the operator rules; 48 of them by B4 alone.
2. The 35e todos of fix lane 4 (rows not ingested: no record shape for KIT, ABILITYCATEGORY, ...; `.MOD` rows of
   another book held as `<kind>_mod/` records; fix lane 3 todos) apply to 3e unchanged. In the 10 committed books:
   5406 rows not ingested (`silent_ni.py . 3e_`), 15 `<kind>_mod/` records (`3e_ogc_renamer`).
3. Third-party COPYRIGHT lines: a todo line in 5 of the 10 committed books (the 4 SRD books and the renamer carry
   none; `python3 -c` over `data/corpus/3e_*/book.json` `todo[].what` holding `third-party COPYRIGHT`): review
   before records ship.

## Open questions for the operator

1. **B4 threshold** (holds 69 `.pcc`, 48 by it alone; example: `3e_dungeons`, 42 such words by `python3 -I b4count.py 3e`, first at
   `3e/alderac_entertainment_group/dungeons/dungeons_abilities_class.lst:6`): keep "over 1", or give an English word
   list / a per-setting name list so the rule reads names, not every non-SRD word?
2. **B3 terms**: check the 2 terms from memory and the plurals against the d20 SRD 3.0 / 3.5 legal text (69 `.pcc`
   are held anyway; the terms hold no book, they redact). Should SRD records that hold a term be redacted (3 records,
   all committed redacted: `3e/wizards_of_the_coast/srd/basics/srd_skills.lst:58`,
   `3e/wizards_of_the_coast/srd/advanced/srd_equip_potions_poisons.lst:79`,
   `3e/wizards_of_the_coast/srd/psionics/srd_spells_psionic.lst:99`)?
3. **pi_review needed** (10 `.pcc`, e.g. `3e_evil`, marked rules words), **permission or policy sentences** (7, e.g.
   `3e_itck`, its `.pcc` `INFOTEXT:` line), **ISLICENSED:YES** (6, e.g. `3e_oathbound`): the 35e questions 1 and 5 of
   fix lane 4, same answer for 3e?
4. **Needs of a held book** (15 `.pcc`): does the hold of the need hold the book (as the tool does now)?
5. **The SRD books' homebrew include** (`3e_srdbasic`, its `.pcc` `PCC:homebrew/conversion_support/...` line; 4 SRD
   books carry it as an excluded need, a todo line): fine to leave it out?

## What in this prompt was wrong

- `docs/stc/stc-50-system-lanes-handoff.md` is not on `origin/tranche-50` (`git show
  origin/tranche-50:docs/stc/stc-50-system-lanes-handoff.md`: "does not exist"; no branch of the three read holds a
  file of that name: `git ls-tree -r --name-only <branch> | grep -i system-lanes-handoff` empty for
  `origin/system/35e`, `origin/develop`, `origin/tranche-50`). Not read.
- P1 "one open third-party book with classes, spells and `.MOD` rows": after B4 no unheld third-party 3e book has all
  three (step P); three small books stand for it.
- B3 "the reviewer's list from memory": the box has a Product Identity list (SRD 5.0, not the d20 SRD 3.x); 2 of the
  reviewer's terms are not in it.
- B4 "a threshold that holds the 12 books": one of them has 0 such words and two have 2; only "over 1" holds all 12
  (the 0 book through its need), so the threshold holds most third-party books (50 of the 62 committed 35e books).
- W2 "after every 20 books": the wide run had 6 books (the rest held), so the status file was committed once.

## Appendix: scratch scripts (not committed tools; run from the repo root)

Taken verbatim from the 35e receipts: `count3.py`, `silent.py` (and `silent2.py`, its header test widened as in
`35e-fix2.md`) of `35e-fix.md`; `h4acc.py` and `r4.py` of `35e-fix3.md` (`h4acc_3e.py`, `r4_3e.py`: `35e` read as
`3e`); `r3.py` of `35e-fix4.md` (`r3_3e.py`: the same). New ones, in short (each imports what it names):

- `silent_ni.py <folder> [<id prefix>]`: for every own file of a tag `silent2.py` skips, the rows (not blank, not
  `#`, not `SOURCE*:`) against `book.json` `files.not_ingested[<path>].rows`; no tool module.
- `crosstab.py <pcc> <folder>`: records by kind folder and the `.pcc` tag of their source file; no tool module.
- `eye.py <folder> <n>`: n records per kind folder (every k-th file), name, description start, source row start.
- `b3reach.py <dir>`: records whose gate strings or file name hold a term of `srd_pi_terms` (`book_lane._norm`,
  `_gate_pattern`).
- `b4count.py <system>`: `len(system_records.unmarked_names(c, p))` per book `.pcc`; `b4hold35.py <empty repo>`:
  `book_lane.hold_reason` for the 12 fix-lane-4 books and the 62 committed 35e books; `b4probe.py`, the first
  version of the count written before the tool function (same 12 counts).
- `w3e.py <log.tsv>`: the wide-run driver (W1).
- `copybase.py` / `copybase_dir.py <dir>`: every record with `data.copy_of` whose path is not in
  `system_lane.loaded_files` of its `.pcc` or `book_lane.copy_base_files`.
- `holdcount.py`, `rulecount3e.py`: the status rows by type and state; the held `.pcc` per rule by
  `book_lane.hold_rules`.

SYSTEM LANE 3e: DONE
