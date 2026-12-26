# System lane receipt: modern (parked branch `system/modern`, not for merge)

Branch `system/modern` from `origin/tranche-50` (no pull request). Pinned oracle: PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). Every command below assumes
`export PCGEN_REPO_DIR=<pcgen checkout> PCGEN_CORPUS_ROOT=<pcgen checkout>/data` and `book_lane_data` on PATH (built
with `RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build --locked --release -p codex-ingest --bin book_lane_data`).
No held or protected name is written in this file (the repo is public).

## Steps

- A1 done: `git checkout -b system/modern origin/tranche-50`.
- A2 done: `e9b0f3f87b` (tools of `system/3e` `7dabdec26d`, files only; 14 files, no hand merge).
- A3 done: `system/modern` `6229a1dd6f`, `system/3e` `37d72fac0d` (cherry-pick), `system/35e` `ee97bfef99`
  (cherry-pick plus a hand fit of the new test); test
  `scripts/tests/test_system_lane_no_protected_names.py::NoProtectedNameInToolFiles`.
- B1 done: `1bd2ebee39`, tests `test_system_lane.py::SystemModern` (2) and the `book_lane_data` unit test
  `a_pathfinder_scope_leaves_out_system_lane_folders`.
- B2 done, no tool change: trial and row-by-row counts below (0 silent rows).
- B3 done: `346c756c86`, test `test_system_lane.py::PccRuleLines` (2).
- B4 done: `7a915bd6b5`, test `test_system_lane.py::SrdReservedPersonNames` (2).
- B5 done: `8fe728e79d` (hold reasons give the place; test `test_system_lane.py::HoldRules`), `e03e5702c8`
  (`COPYRIGHT:` lines, artwork sentences; test `test_system_lane.py::CopyrightPermission` (2)), `83e6458b76`
  (the `None` deity row; test `test_system_lane.py::NoDeityRow`).
- Step P done: `43b8244427` (`modern_modernbasics`), `190f153b6c` (`modern_moderndispatch067`).
- Step W done: W1 13 books committed (`671b9ed60e` to `48010d947f`), W2 status file `a4b3aa43e8` (one, at the end:
  13 commits, fewer than 20), W3 checks below. Receipt: this commit.

## Step A

- A1: `git checkout -b system/modern origin/tranche-50`. `origin/system/modern` did not exist (`git branch -r | grep
  system/` listed `system/35e`, `system/3e`, `system/deadlands`), so the start again rule did not apply.
- A2: `git diff --name-only origin/tranche-50...origin/system/3e -- scripts crates docs/testing` lists 14 files.
  `git diff --name-only $(git merge-base origin/tranche-50 origin/system/3e) origin/tranche-50 -- scripts crates
  docs/testing` prints nothing: `tranche-50` did not change them since, so no hand merge. Taken with
  `git checkout origin/system/3e -- <the 14>`.
  Tests: `python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py -q`
  113 passed; `cargo test --locked --release -p codex-ingest --test book_lane_data_writes_only_its_folder` 2 passed;
  `python3 scripts/test_inventory.py check` `ok: 1452 units = 1452 inventory rows`;
  `python3 scripts/book_inventory_producer.py --check --out docs/work-inventory.pathfinder-1e-added.json`
  `OK ... books=23`.
- A3, the names, by a command: scratch `a3names.py` (appendix) collects every name of a `NAMEISPI:YES` row of every
  `.lst` under `35e/`, `3e/`, `modern/` (`system_records.file_pi_marks`, i.e. `pi_row_names`: identity, `KEY:`,
  `OUTPUTNAME:`, each also without a trailing ` (...)`): `marked names 3414; not rules words 3314` (rules words of the
  three systems; modern's from its MSRD folder). Over the whole of `scripts/` with case ignored it finds 2304 lines in
  over 200 files; nearly all are ordinary English words some row marks (the most frequent in the tool files: the
  lane's own word for the PCGen checkout, `duplicate`, the Python builtin `enumerate`). So the rule of the guard
  (below) drops ordinary words, and its scope is the lane's tool files.
  **Decision (the rule)**, in the guard test's docstring: a rules word, a word of the SRD rows
  (`system_records.srd_words`) or a Python builtin or keyword is no protected name; words are matched across any run
  of marks (`_`, `-`, `.`, space), as the gate's `book_lane._norm`; a name whose every word the data of the three
  systems also writes in lower case is an ordinary word and is matched only as written (case kept); every other
  name with case ignored (so `<name>_feats.lst` is found).
  **Decision (the scope)**: the guard reads the 13 lane files (the 12 the 3e branch carries under `scripts/` and
  the guard itself), not every file under `scripts/`: the other files are not this lane's write scope; by the same
  rule they hold many hits (`python3 -I a3scan.py .` over all of `scripts/`, the case-ignored first version: 1866
  lines in 211 files; most are ordinary words and Pathfinder names of other tools). Todo 1.
  Red first (the guard on the tool files before the change, in a scratch worktree of `e9b0f3f87b`): 68 lines:
  `scripts/tests/test_system_records.py` 42, `scripts/tests/test_system_lane.py` 21, `scripts/system_records.py` 5
  (the reviewer counted 67, 41 in the first file: one line more by this rule, not traced). The names: 10 distinct
  setting names (deity, race, place, class, weapon and spell names of the setting the reviewer named, the marked
  language name of a Paizo setting, and one name of another 35e setting), with their lowercase and `_` forms.
  Each replaced by `a3replace.py` (appendix) with an invented name of the same shape (same word count, same `(...)`,
  `[NAME]`, `'s`, `_`, `-`, `.`); the real description text one fixture copied (a deity row's `DESC`) got invented
  text. Green after: the guard 3 passed; `python3 -m pytest scripts/tests/test_system_lane.py
  scripts/tests/test_system_records.py scripts/tests/test_system_lane_no_protected_names.py
  scripts/tests/test_test_inventory.py -q` 96 passed; Pathfinder producer `--check` `OK ... books=23`;
  `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows` (one row added).
  Guard tests: no tool file holds a name; the data marks names (the guard is not empty); a planted marked name is
  found in a `_` lowercase file name and as written, and plain text is not.
- A3 on the two other branches (each one new commit, a normal push, in a scratch worktree):
  - `system/3e`: `git cherry-pick 6229a1dd6f` applied clean, `37d72fac0d`; `python3 -m pytest
    scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
    scripts/tests/test_system_lane_no_protected_names.py -q` 86 passed; inventory check `ok: 1453 units`.
  - `system/35e`: the cherry-pick applied clean, but the guard errored there: that branch has no
    `system_records.srd_words` and no `scripts/srd_pi_terms.txt` (both 3e-lane additions). Fitted by hand in the
    same commit: the guard reads the SRD rows' words itself when `srd_words` is absent (every `.lst` row under the
    system's SRD folder), and its file list leaves out the term file. Without the SRD words it flagged 5 lines of
    ordinary marked words (Pathfinder book titles and a fixture key), so the fallback is needed. `ee97bfef99`;
    the same three test files 80 passed; inventory check `ok: 1453 units`. No book data changed on either branch
    (`git show --stat` of each: `scripts/` and `docs/testing/` only).

## Step B

- B1 done. As `3e-tool.md` B1: the only system entry of the Python tools is `system_lane.SYSTEMS`
  (`grep -n "'35e'\|\"35e\"\|'3e'\|\"3e\"\|rsrd" scripts/book_lane.py scripts/system_lane.py scripts/system_records.py
  scripts/system_lane_status.py scripts/system_lane_trial.py`: only the two entries). Added
  `"modern": {"game_mode": "Modern", "core": "modern/wizards_of_the_coast/msrd"}`: game mode `Modern` (every modern
  `.pcc` says `GAMEMODE:Modern`: `grep -h '^GAMEMODE' $(find "$PCGEN_CORPUS_ROOT/modern" -name '*.pcc') | sort | uniq -c`
  `55 GAMEMODE:Modern`; the folder `system/gameModes/Modern` exists); the SRD books are the 16 `.pcc` under the MSRD
  folder (`find "$PCGEN_CORPUS_ROOT/modern/wizards_of_the_coast/msrd" -name '*.pcc' | wc -l`; basics, arcana,
  future, menaces and their campaign `.pcc`); the folder `modern/wizards_of_the_coast/d20_modern_weapons_locker` is
  a WotC book that is not MSRD and not in `core`. Id prefix `modern_`, files `modern-status.md` / `modern-holds.tsv`
  follow from the entry (`book_lane.holds_file`, `system_lane_status.main`). Test
  `scripts/tests/test_system_lane.py::SystemModern` (2; red first: `KeyError: 'modern'` and `in_game_mode` False):
  the entry, `system_of`, `holds_file`, `system_of_id`, the core book id `modern_modernbasics`, unique `modern_` ids
  over every modern `.pcc`, `mode_hold` none, rules words `strong` (a class) and `firearm` (a TYPE part), SRD word
  `pistol`.
  **Also in B1** (found by reading the writer): `crates/codex-ingest/src/bin/book_lane_data.rs`
  `SYSTEM_LANE_FOLDERS` listed `35e` only, so on this branch a Pathfinder run's member typing would read `modern_`
  (and on `system/3e`, `3e_`) records into its scope. Now `["35e", "3e", "modern"]`; its unit test gained 3 asserts
  (red first: `assertion failed: !in_scope("Pathfinder", "pathfinder", "3e/wizards_of_the_coast/srd/basics")`).
  `system/3e` keeps the old list (only the A3 commit goes there): todo 2.
  35e and 3e unchanged: `python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
  scripts/tests/test_system_lane_no_protected_names.py -q` 118 passed (113 + 3 guard + 2); `cargo test --locked
  --release -p codex-ingest --bin book_lane_data` 1 passed, `--test book_lane_data_writes_only_its_folder` 2 passed;
  Pathfinder producer `--check` `OK ... books=23`.
- B2 done, no tool change. `python3 scripts/system_lane_trial.py modern --out <scratch dir outside the repo> --keep`
  at `b8fbf2f82b` (B1), 1 min 42 s (`time`): `totals: books 52; green 0; yellow 15; red 37; pcgen 11833; held 11833;
  not written 0; todo 151; records 14386`. Every red book is red only for a hold (`grep -P '^modern_\S+\tred' <log> |
  awk -F'\t' '$8 !~ /^held: /' | wc -l` 0). Yellow: the 13 MSRD books and 2 third-party books. Tags of modern
  (`cat $(find "$PCGEN_CORPUS_ROOT/modern" -name '*.pcc') | grep -v '^\s*#' | grep -oE '^[A-Z!]+:' | sort | uniq -c`):
  every file tag is one the tools read (`ABILITY`, `CLASS`, `EQUIPMENT`, `EQUIPMOD`, `LANGUAGE`, `RACE`, `SKILL`,
  `SPELL`, `TEMPLATE`) or a kind with no record shape (`ABILITYCATEGORY`, `ALIGNMENT`, `ARMORPROF`, `BIOSET`,
  `COMPANIONMOD`, `DATACONTROL`, `KIT`, `LSTEXCLUDE`, `SAVE`, `SHIELDPROF`, `SIZE`, `STAT`, `WEAPONPROF`), each a
  counted todo line of `book.json`. The modern shapes the prompt names are rows of read tags: occupations are
  `ABILITY` rows (`modernbasics_abilities_occupations.lst`), vehicles and firearms `EQUIPMENT` rows, wealth a token
  of those rows (kept in `raw_tokens`). Row by row: `python3 -I silent2.py <scratch dir>` (fix lane 2's script,
  verbatim from `35e-fix.md` with the `35e-fix2.md` header change): `rows 17594; books 52; silent rows 0 in 0
  book(s)`; my own rule for the kinds `silent2.py` skips, `python3 -I silent_ni.py <scratch dir>` (appendix; imports
  no tool module; reads each own file's tag from the `.pcc` line that lists it): `not-ingested files 81; rows 6064;
  files whose book.json count differs or is missing 0; own files of an unknown tag 0`. So 0 silent rows.
  Records over `pcgen` (`modern_futurebasics` 436 of 227, `modern_futuremecha` 242 of 217): `.MOD` rows of another
  MSRD book's records, held as `<kind>_mod/` records (`rows.mod_rows_as_records` 209 in `modern_futurebasics`),
  the tool's G7 rule, counted and with a todo line.
- B3 done. **The tag list, by a command** over every `.pcc` of the three systems (every tab field, comments
  skipped): `cat $(find "$PCGEN_CORPUS_ROOT"/35e "$PCGEN_CORPUS_ROOT"/3e "$PCGEN_CORPUS_ROOT"/modern -name '*.pcc') |
  tr -d '\r' | grep -v '^\s*#' | awk -F'\t' '{print $1}' | grep -oE '^\s*!?[A-Z][A-Z0-9_]*:' | sort | uniq -c`
  (first fields) and the same `awk` over fields 2 and up (later fields hold only `STATUS`, `URL`, `HIDETYPE`,
  `COMPANIONLIST`). Sorted by hand into: file lines (a tag of a listed file: `ABILITY`, `ABILITYCATEGORY`,
  `ALIGNMENT`, `ARMORPROF`, `BIOSET`, `CLASS`, `COMPANIONMOD`, `DATACONTROL`, `DEITY`, `DOMAIN`, `EQUIPMENT`,
  `EQUIPMOD`, `KIT`, `LANGUAGE`, `LSTEXCLUDE`, `PCC`, `RACE`, `SAVE`, `SHIELDPROF`, `SIZE`, `SKILL`, `SPELL`, `STAT`,
  `TEMPLATE`, `WEAPONPROF`); licence or info lines (`COPYRIGHT`, `COVER`, `DESC`, `INFOTEXT`, `ISLICENSED`,
  `ISMATURE`, `ISOGL`, `LICENSE`, `LOGO`, `URL`); campaign setting lines (`BOOKTYPE`, `CAMPAIGN`, `GAMEMODE`, `GENRE`,
  `KEY`, `PRECAMPAIGN` and `!PRECAMPAIGN`, `PUBNAMELONG`, `PUBNAMESHORT`, `PUBNAMEWEB`, `RANK`, `SETTING`,
  `SHOWINMENU`, `SOURCEDATE`, `SOURCELONG`, `SOURCESHORT`, `SOURCEWEB`, `STATUS`, `TYPE`). **Rule lines: the rest,
  `ALLOWDUPES`, `BONUS`, `COMPANIONLIST`, `DEFINE`, `FORWARDREF`, `HIDETYPE`.** **Decision**: the tool takes the
  complement (`system_lane.PCC_INFO_TAGS`, `PCC_SETTING_TAGS`, the file tags of `book_inventory_producer`), so a
  tag not seen in this data is a rule line too (the safe side). `system_lane.pcc_rule_lines`: `{line, tag, text}`
  of every tab field; `book_lane.run_system` writes `rows.pcc_rule_lines` (redacted like the rest of `book.json`) and
  one todo line `<n> .pcc rule line(s) (<tags>) not ingested ...` with a `grep -n` command. Test
  `scripts/tests/test_system_lane.py::PccRuleLines` (2; red first: `no attribute 'pcc_rule_lines_of'` and
  `KeyError: 'pcc_rule_lines'`). Count two ways: the tool (`python3 -c` over `system_lane.system_pccs(c, s,
  homebrew=True)` with `pcc_rule_lines`): 35e 187 lines in 35 `.pcc`, 3e 37 in 9, modern 19 in 6 (`ALLOWDUPES` 6,
  `HIDETYPE` 12, `FORWARDREF` 1); `awk` over every tab field of every `.pcc` (`... | awk -F'\t' '{for(i=1;i<=NF;i++)
  {f=$i; sub(/^[ \t]+/,"",f); if(f ~ /^(BONUS|HIDETYPE|ALLOWDUPES|COMPANIONLIST|FORWARDREF|DEFINE):/) n++}} END{print
  n}'`): 187, 37, 19. Agree. Tests: the six unit test files 120 passed; Pathfinder producer `--check` `OK ...
  books=23`. 35e and 3e books run again would gain this todo line where they hold such lines (none is run again
  here).
- B4 done. **No d20 Modern SRD legal text on the box**: `grep -rli "product identity" "$PCGEN_CORPUS_ROOT/modern"`
  lists third-party OGL texts and rows only (first 10: 4 `OGL.txt` of 3 publishers and 6 `.pcc`/`.lst` of 2 books);
  `modern/wizards_of_the_coast/msrd/OGL.txt` (36 lines, `wc -l`) is the licence and its Section 15, no Product
  Identity list. So no MSRD term is added from a text. The 18 reserved person names (the reviewer's list from memory:
  13 wizards of spell names, 5 makers of magic items) are added **from memory**, in a section `# reserved person
  names` at the end of `scripts/srd_pi_terms.txt`; the header says which terms are from a text on the box (the SRD
  5.0 list of 3e B3) and which from memory. Rules-word check by command (`python3` over the 18 with
  `system_records.rules_words` and `srd_words` of 35e, 3e, modern): 0 of 18 is a rules word or an SRD word, so none
  is left out. Reach: 0 of 18 occurs in any `.lst` row of 35e, 3e or modern (whole word, case ignored; the PCGen data
  already uses the SRD's renamed spell and item names), so no record of any system changes; the terms screen what a
  book might add. Terms in the file: 74 (`grep -vc '^#\|^$' scripts/srd_pi_terms.txt`; 56 before). Test
  `scripts/tests/test_system_lane.py::SrdReservedPersonNames` (2; red first: `0 != 18` and `[] is not true`): the
  section holds 18 terms, all read by `srd_pi_terms`, none a rules word; a spell named with the first in the
  possessive is redacted in every file of the folder and the gate is green; the last planted in a description turns
  the gate red. The test reads the names from the file and writes none. Tests: the six unit files 122 passed;
  Pathfinder producer `--check` `OK ... books=23`.
- B5 done. The hold rules are kept as they are, `many unmarked names` with the 3e threshold
  (`book_lane.UNMARKED_NAMES_OVER` = 1, unchanged). Three changes, each TDD:
  - **Hold reasons give the place** (`8fe728e79d`; found in the trial, not in the prompt): the reason of the
    permission rule quoted the sentence (`perm[0][:160]`) and the designation rule the term, and the reason goes into
    the committed status file. On modern one such sentence begins with a trademarked setting name (the reason of
    `modern_ds_oql` in the first trial log). Now `permission or policy sentence in its .pcc (line(s) <n>, ...)`
    (`book_lane.permission_line_places`) and `... designates closed or Product Identity: <file>:<line>, ...`.
    `book.json` `license.permission_lines` and `LICENSE.json` `notice` keep the sentence (a held book is never
    committed). Tests changed: `HoldRules::test_each_rule` and `::test_status_held_column_count_and_todo` asserted
    the old quoting (`"Community Use Policy"` in the reason, `"Zorbian"`); now they assert the line and that the
    sentence is absent (red first: `'permission or policy sentence in its .pcc (line(s) 4)' not found in
    "permission or policy sentence in its .pcc: 'INFOTEXT:This dataset ...'"`). The status files of `system/35e`
    and `system/3e` still quote sentences (their data is not changed here): todo 3.
  - **`COPYRIGHT:` lines** (`e03e5702c8`): `permission_line_places` reads `COPYRIGHT:` lines too, split into
    sentences (`(?<=[.!?;])\s+`); a sentence with a permission word holds unless it speaks of artwork, a cover or a
    logo (`book_lane.ARTWORK_ONLY`: art, artwork, artist, cover, logo, illustration, image, map, cartography).
    **Decision**: the artwork exemption reads `COPYRIGHT:` sentences only; an `INFOTEXT:`/`LICENSE:` sentence holds
    as before (the safe side). Test `scripts/tests/test_system_lane.py::CopyrightPermission` (2; red first:
    `unexpectedly None` for a trademark-permission sentence; 3 artwork, cover and logo sentences hold nothing).
    Reach (`python3` over every `.pcc` of the three systems, `PERMISSION` on `COPYRIGHT:` values): 71 `COPYRIGHT:`
    lines hold a permission word (`grep -n -i -E '^COPYRIGHT:.*(permission|trademark|community use|used
    under|closed content|authori[sz]ed)' $(find 35e 3e modern -name '*.pcc') | wc -l` in `$PCGEN_CORPUS_ROOT`: 71),
    70 of them are artwork sentences (`Included artwork is <artist> and is included by permission.`); the 71st sits in
    a `.pcc` whose `INFOTEXT:` already holds it. `.pcc` held by a `COPYRIGHT:` sentence alone: 0 in 35e, 3e and
    modern, so no book changes.
  - **The `None` deity row** (`83e6458b76`): `system_records.NO_DEITY_NAMES` (`none`); `book_kind_names` skips a
    row whose names are all in it, and `finish_book` first calls `restore_no_deity`: a deity record the writers
    renamed whose unit is named `None` gets back its row's name, key, `record_key` and tokens (the writers'
    blacklist screen run again), loses `codex_generated_name` and `rename`, and its file is named by the row
    (`none.json`). **Decision**: in the lane's finishing step, not in the shared writer
    (`ingest_simple_filename_kinds.NAME_ALWAYS_PI_KINDS`): Pathfinder's core deity file has a `None` row too
    (`grep -rlnP "^None\t" --include='*.lst' pathfinder starfinder` in `$PCGEN_CORPUS_ROOT` lists
    `cr_deities.lst` and `scr_deities.lst`), so the writer must not change. Test
    `scripts/tests/test_system_lane.py::NoDeityRow` (red first: `'None' unexpectedly found in {'None', '<the other
    deity>'}`): the record keeps `None`, `FACT:Symbol|None` and the description `None`, licence `OGL`; another deity
    row is still renamed and redacted elsewhere. Reach: modern `.pcc` list no `DEITY:` file (`grep -c` above: no
    `DEITY:` tag in modern), so no modern record changes; the `None` rows are in 35e (3 files) and 3e (1 file:
    `grep -rnP "^None\t" --include='*deit*' 35e 3e modern`): the committed `3e_srdbasic` and `35e_rsrd_basics` deity
    records would change if run again (not run: their branches keep their data).
  Tests after B5: the six unit files 125 passed; Pathfinder producer `--check` `OK ... books=23`.

## Trial totals

- After B1 (`b8fbf2f82b`): `totals: books 52; green 0; yellow 15; red 37; pcgen 11833; held 11833; not written 0;
  todo 151; records 14386`.
- After B5 (`7763a143f8`, `python3 scripts/system_lane_trial.py modern --out <scratch> --keep`, 1 min 59 s):
  `totals: books 52; green 0; yellow 15; red 37; pcgen 11833; held 11833; not written 0; todo 156; records 14386`
  (5 more todo lines: B3's rule lines in 5 books); every red book is red only for a hold
  (`grep -P '^modern_\S+\tred' <log> | awk -F'\t' '$8 !~ /^held: /' | wc -l` 0).

## Step P

**Decision (the books)**: the core book is `modernbasics.pcc` (`modern_modernbasics`): `msrd_basics.pcc` beside it
lists only `.pcc` files and `_universal/races.lst`, so it is a campaign (no own file). The second: of the 2
third-party books no rule holds (the trial: `modern_moderndispatch067`, `modern_combathero`), both have classes and
own `.MOD` rows; `modern_moderndispatch067` is taken (its folder's `OGL.txt` is the plain licence; the other one's
is read in W by the designation rule). Each: `python3 scripts/book_lane.py needs <pcc>`, `run --id <id>
--pcgen-path <pcc>`, `check --id <id>`. Way 1 is the tool (`book.json` `kinds` pcgen and held, `rows`); way 2 is
`python3 -I count3.py "$PCGEN_CORPUS_ROOT/<pcc>" data/corpus/<id>` (fix lane 1's script, verbatim) and `python3 -I
crosstab.py <pcc> data/corpus/<id>` (appendix: records by folder and by the `.pcc` tag of their source file).

- `modern_modernbasics` (`modern/wizards_of_the_coast/msrd/basics/modern_basics/modernbasics.pcc`): `needs`: the
  campaign `modern_msrd_basics` only. Check yellow, 12 todo lines (10 not-ingested kinds, 1 `.MOD` row held as a
  record, 1 for 6 `.pcc` rule lines). Tool: ability 211, class 45, class_feature 105, equipment 287,
  equipment_modifier 43, feat 98, language 134, monster 23, monster_ability 335, race_trait 52, skill 69, template
  35 (1437; pcgen = held for every kind) plus 1 `ability_mod/` record = 1438 files; `rows.mod_rows_merged` 3,
  `mod_rows_as_records` 1, `mod_rows_not_merged` 0, `pcc_rule_lines` 6. count3: ABILITY 791 candidate rows + 10 of
  11 Internal rows cited, CLASS 45, EQUIPMENT 287, EQUIPMOD 43, LANGUAGE 134, RACE 23, SKILL 69, TEMPLATE 35;
  `records: 1438 candidate rows: 1427 internal rows cited: 10`; 0 candidate rows with no record; 1 record citing no
  candidate row; own `.MOD` rows 4, "naming a key an own row of the tag declares: 4". crosstab: ABILITY 802 =
  ability 211 + ability_mod 1 + class_feature 105 + feat 98 + monster_ability 335 + race_trait 52; RACE 23 =
  monster 23; every other tag equals its one kind. **Agree but one named gap**: the 4th own `.MOD` row
  (`modernbasics_abilities_occupations.lst:42`, `CATEGORY=Internal|<key>.MOD`) names an own row that is a
  `CATEGORY:Internal` row with no token the tool counts as a unit (`modernbasics_abilities_racial.lst:4`, listed in
  `rows.not_units`); count3 counts it as declared, the tool has no record to merge it into and writes it as the
  `ability_mod/` record with its todo line. The 1 Internal row not cited is that one.
- `modern_moderndispatch067` (`modern/rpg_objects/modern_dispatch/067_the_precinct/moderndispatch067.pcc`): no
  need; check yellow, 2 todo lines (a third-party `COPYRIGHT:` line; 24 `.MOD` rows held as records). Tool: class 2;
  24 `feat_mod/` records (`rows.mod_rows_as_records` 24); count3: CLASS 2 candidate rows, 2 cited; own `.MOD` rows
  24, 0 naming an own key, 24 records citing no candidate row (each a `.MOD` row: count3 counts no `.MOD` row as a
  candidate). crosstab: ABILITY 24 = feat_mod 24, CLASS 2 = class 2. By `grep`: `grep -c '\.MOD'
  moderndispatch067_feats_mod.lst` 24; `grep -v '^#' moderndispatch067_classes.lst | grep -c '^CLASS:'` 6 (2
  classes, each with 2 further `CLASS:` lines held in its record: `rows.not_units`). Agree.
- By eye, `python3 -I eye.py data/corpus/<id> 5` (appendix): 5 records of each of the 13 kind folders of
  `modern_modernbasics` (61) and all 7 kind-folder picks of the other (2 classes, 5 `feat_mod`): name, description
  and licence against the source row: all match (names as written, `OUTPUTNAME` kept as a token, `.MOD` records
  carry `mod_of` and the row's tokens; every record `OGL`). **Open question** (not a hold): MSRD equipment rows
  name real-world makers' products (cars, firearms; e.g. `modernbasics_equip_vehicles.lst:22`); they are in the open
  MSRD text itself and no row marks them, so they are kept.

## Step W

- W1. Driver `python3 -I w_modern.py <log.tsv>` (appendix: `w.py` of `35e-fix2.md` adapted; the hold rules are the
  tool's, `book_lane.hold_reason`, read before and after the run, plus `w.py`'s own check that the id holds no
  marked name), one process, at `cc5290d76a`, 1 min 40 s (`time`). `python3 scripts/system_lane_status.py modern
  --todo` listed 13 books (it leaves held and done books out). Result (`cut -f2 <log.tsv> | sort | uniq -c`): 13
  committed, all yellow, one commit and one push each: `modern_combathero` `671b9ed60e`, `modern_arcanabasics`
  `0fca5efef7`, `modern_arcanacreatures` `5976627604`, `modern_arcanapsionics` `1754e7b652`,
  `modern_moderncreatures` `6a8d0ab6af`, `modern_modernfx` `c6b5dafad5`, `modern_futurebasics` `00a8f0b98a`,
  `modern_futurecybernetics` `12b5d84c24`, `modern_futureequipment` `32426a889a`, `modern_futuremecha`
  `fcc23dbc45`, `modern_futuremutations` `a77714a99c`, `modern_futurerobots` `c57a7b16a6`, `modern_menaces`
  `48010d947f`; 0 held at run time, 0 red. The 37 held `.pcc` were not run (no folder of theirs was written in the
  repo).
- W2. `python3 scripts/system_lane_status.py modern` by the driver at the end, commit `a4b3aa43e8`. **Totals line:
  `pcc 55; books 52 (open 52); campaigns 3; homebrew 0; other game mode 0; folders on branch 15; done 15; held 37;
  check green 0; check yellow 15; check red 0; records 5520`.**
- W3, over the 15 committed folders, at `a4b3aa43e8` (each: the command, then what it printed):
  - 0 silent rows: `python3 -I silent2.py . $(ls -d data/corpus/modern_* | xargs -n1 basename)`: `rows 6648; books
    15; silent rows 0 in 0 book(s)`; `python3 -I silent_ni.py . modern_`: `not-ingested files 37; rows 3629; files
    whose book.json count differs or is missing 0; own files of an unknown tag 0`.
  - `.MOD` rows and self entries: `python3 -I h4acc_modern.py data/corpus` (fix lane 3's `h4acc.py`, prefix
    `modern_`): `records 5520; outside *_mod with a .MOD source row 0; with a self entry in data.mods 0`.
  - `.COPY=` bases: `python3 -I w3check.py` (appendix): `committed books 15; records with copy_of 3; base outside
    loaded/need/SRD files 0; base found nowhere 0` (allowed: `system_lane.loaded_files` of the `.pcc` and
    `book_lane.copy_base_files`).
  - Product Identity, same script, its own matcher (not the gate's `_norm`: any run of non-letters a break, case
    ignored, over every record string but path fields and token keys, and the record's path in the book):
    `marked names screened (own and needs, not rules words, sum over books) 0; names of own redacted records 0;
    fixed terms 74`; `records with a hit: marked 0; own redacted names 0; fixed terms 0`. No committed book or need
    marks a row `NAMEISPI:YES` (the 13 MSRD books and the 2 third-party books), and no record was renamed
    (`codex_generated_name`), so only the fixed terms are a real screen here (74 terms x 15 books).
  - Holds: same script: `committed books with a hold reason 0`.
  - Status file: same script: `status rows 55; column counts [12]; committed books whose row disagrees 0; rows
    saying folder yes with no folder 0` (a row agrees when folder yes, check green or yellow and held `-`).
  - Only JSON: `find data/corpus/modern_* -type f ! -name '*.json' | wc -l` 0 (of 5550 files: `find
    data/corpus/modern_* -type f | wc -l`); `git ls-files 'data/corpus/modern_*' | awk '!/\.json$/' | wc -l` 0 (of
    5550).
  - `<kind>_mod` records per book, two ways: `for d in data/corpus/modern_*; do n=$(find $d -path '*_mod/*.json' |
    wc -l); [ $n -gt 0 ] && echo "$(basename $d) $n"; done` and `w3check.py` (by folder name), both:
    `modern_arcanabasics 278`, `modern_combathero 38`, `modern_futurebasics 209`, `modern_futuremecha 25`,
    `modern_modernbasics 1`, `modern_moderndispatch067 24`, `modern_modernfx 1`; total 576 (`find
    data/corpus/modern_* -path '*_mod/*.json' | wc -l`). A third count, `book.json` `rows.mod_rows_as_records` per
    book, gives the same 7 numbers.
  - Status file and receipt against marked names and terms (the A3 guard's rule, `hits` of
    `test_system_lane_no_protected_names.py` over the two files; the terms by `book_lane._gate_pattern`): 0 term
    lines; 1 marked-name line, `modern-status.md:34`, where the match is a folder name inside the PCGen path column
    (a place; no reason text holds a name).

## The books

Committed 15, held 37, red 0 (`docs/stc/system-lanes/modern-status.md` totals; `git ls-tree -d --name-only
origin/system/modern data/corpus/ | grep -c modern_` 15). Status rows 55 = 52 books + 3 campaigns
(`awk -F' \\| ' '/^\| modern_/{print $3}' docs/stc/system-lanes/modern-status.md | sort | uniq -c`: 52 book, 3 campaign;
the campaigns are the MSRD `msrd_basics`, `msrd_arcana`, `msrd_future`, not lane books). Held `.pcc` per rule (a
`.pcc` counts under each rule that holds it; `python3 -I holdcount_modern.py`, appendix, by `book_lane.hold_rules`):
**many unmarked names 37; needs a held book 10; permission or policy sentence 3; ISLICENSED:YES 2; pi_review needed
2**. Held by `many unmarked names` alone: 25. Hand list lines: 0 (`modern-holds.tsv` is not written: no book was
taken off by hand).

**`many unmarked names`**: threshold "more than 1" (`book_lane.UNMARKED_NAMES_OVER` = 1, 3e's). The held books
with their counts, sorted (`python3 -I holdcount_modern.py`, `len(system_records.unmarked_names(c, p))`):
2 `modern_moderndispatch002`, 2 `modern_moderndispatch075`, 2 `modern_moderndispatch115`, 3 `modern_covert_hero`,
5 `modern_dispatch_47_new_tortuga`, 5 `modern_moderndispatch108_teamwork_mechanics`, 7 `modern_moderndispatch090`,
8 `modern_starshipconstruction`, 9 `modern_firearmarcana`, 10 `modern_gangland`, 10 `modern_moderndispatch006`,
10 `modern_rocketrangers`, 11 `modern_moderndispatch001`, 11 `modern_moderndispatch010`, 12
`modern_moderndispatch009`, 13 `modern_gunpowderplots`, 14 `modern_bng_ivs`, 18 `modern_on_the_ground`, 20
`modern_bnc`, 22 `modern_bns_hfngp`, 25 `modern_blood_and_secrets`, 25 `modern_waronterror`, 30
`modern_roaring20s`, 38 `modern_bng_soldiers`, 39 `modern_22talenttrees`, 39 `modern_bns_pr`, 48
`modern_merchantspiratesandsmugglers`, 69 `modern_modernmagicvol1`, 95 `modern_mpc`, 97 `modern_bnr2`, 119
`modern_bloodandblades`, 122 `modern_dark_inheritance`, 143 `modern_ds_oql`, 183 `modern_modernmilitary`, 192
`modern_martialmayhem`, 284 `modern_pulpfantasy`, 433 `modern_weaponslocker`. 37 of 39 third-party book `.pcc`
are over it (the 2 under it, both at 1, are committed); the 13 MSRD books are never counted.

## What is not covered (AGENTS.md rule 7)

- **The B4 rule of 3e (`many unmarked names`) is a blunt screen**: with no English word list on the box, every
  capitalised word of names and `DESC` values that no MSRD row holds counts, ordinary English included. It holds 37
  of 39 third-party `.pcc` (25 by it alone). It reads names and `DESC` only; a name written in lower case or in
  another token is not counted; at most 1 such word passes in a committed book.
- **Product Identity checks of the committed books are thin**: no committed book or need marks any row
  `NAMEISPI:YES` and no record was renamed, so the marked-name and own-redacted-name scans had nothing to look for;
  only the 74 fixed terms were screened. Real-world brand names in MSRD equipment rows (cars, firearms) are not
  screened by any rule (open question 3).
- **The fixed terms**: no d20 Modern SRD legal text on the box; the 18 B4 person names and the 2 of 3e B3 are from
  memory; matching is whole words, so a term glued to another word is not found.
- **The A3 guard** reads the 13 lane files only, not all of `scripts/` (todo 1); its rule treats a marked name the
  data also writes in lower case as an ordinary word (matched with case kept), so such a name written in lower case
  in a tool file is not found.
- **B3 rule lines** are listed, not interpreted: their rules (`HIDETYPE`, `ALLOWDUPES`, `FORWARDREF`) reach no
  record (12 lines in 3 committed books: `python3 -c` over `book.json` `rows.pcc_rule_lines`).
- **B5**: the artwork exemption reads `COPYRIGHT:` sentences only, by a word list (art, artwork, cover, logo, ...);
  a sentence that names artwork and something else is exempt too. The `None` rule knows one name (`none`).
- **Tool tests**: unit tests of the changed files only (`test_system_lane.py`, `test_system_records.py`,
  `test_book_lane.py`, `test_system_lane_trial.py`, `test_book_inventory_producer.py`,
  `test_system_lane_no_protected_names.py`: 125 passed at `83e6458b76`; the `book_lane_data` unit and folder tests);
  Pathfinder by `book_inventory_producer.py --check` (`OK ... books=23`); no Pathfinder or Starfinder run end to end;
  no 35e or 3e book run again (B3, B4 and B5 would change some of their results: new todo lines, the `None` deity
  records of `3e_srdbasic` and `35e_rsrd_basics`).
- **The 15 committed books** are 13 MSRD books (5451 of 5520 records: `find data/corpus/modern_* -name '*.json' !
  -name book.json ! -name LICENSE.json | grep -v -e combathero -e moderndispatch067 | wc -l`) and 2 small
  third-party books (69 records, the same `find` on their two folders); the `.COPY=` base check covers 3 records.

## Todo

1. The rest of `scripts/` (not the lane's tools) is not screened by the guard: many hits by the case-ignored rule,
   most of them ordinary words or Pathfinder names (A3).
2. `system/3e` `book_lane_data.rs` `SYSTEM_LANE_FOLDERS` still lists `35e` only (B1; the prompt allows only the A3
   commit there): a Pathfinder run on that branch would read `3e_` records into its member-typing scope.
3. `system/35e` and `system/3e` `*-status.md` and their tools still quote permission sentences in the `held`
   column (B5); those branches are not changed beyond A3.
4. **37 books held** (status file; `python3 -I holdcount_modern.py`): they stay off the branch until the operator
   rules; 25 of them by `many unmarked names` alone.
5. Rows not ingested in the 15 committed books: 3629 rows of 37 files of kinds with no record shape
   (`silent_ni.py . modern_`); 576 `<kind>_mod/` records (`.MOD` rows of another book's records, not merged); 12
   `.pcc` rule lines in 3 books.
6. Third-party `COPYRIGHT:` lines: a todo line in 2 of the 15 committed books (`modern_combathero`,
   `modern_moderndispatch067`; `python3 -c` over `book.json` `todo[].what` holding `third-party COPYRIGHT`): review
   before records ship.

## Open questions for the operator

1. **`many unmarked names` threshold** (holds 37 `.pcc`, 25 by it alone; sorted list above, lowest counts 2, 2, 2,
   3): keep "more than 1", or give an English word list / a per-setting name list?
2. **`modern_weaponslocker`** (`modern/wizards_of_the_coast/d20_modern_weapons_locker/weaponslocker.pcc`): a Wizards
   of the Coast book that is not MSRD; held now by `many unmarked names` (433). Should it stay held whatever the
   threshold (non-SRD publisher content), as 35e's monster manual book was?
3. **Real-world brand names in MSRD equipment** (e.g. `modernbasics_equip_vehicles.lst:22`; cars and firearms):
   they are in the open MSRD text and no row marks them; kept. Right?
4. **The 18 reserved person names** (B4, from memory) and the 3e lane's 2: check them against the d20 SRD legal
   text; and is a d20 Modern SRD Product Identity list wanted (none on the box)?
5. **pi_review needed** (2 `.pcc`, marked rules words), **permission or policy sentences** (3), **ISLICENSED:YES**
   (2), **needs of a held book** (10): the 35e questions 1, 2 and 5 of fix lane 4, same answer for modern?
6. Bring the B1 writer fix (`SYSTEM_LANE_FOLDERS`) and the B5 reason fix to `system/3e` and `system/35e` (todo 2,
   3)?

## What in this prompt was wrong

- `docs/stc/stc-50-system-lanes-handoff.md` is not on `origin/tranche-50` (`git show
  origin/tranche-50:docs/stc/stc-50-system-lanes-handoff.md`: "does not exist"), as the 3e lane found. Not read.
- A3 "67 lines: 41, 21, 5": the guard's rule finds 68 (42, 21, 5); the extra line not traced. The reviewer's names
  are also in the tool's docstrings and in lowercase `_` forms (file names in fixtures), which a search of the names
  as written misses.
- B2 "occupations, wealth, vehicles, firearms ... that the tools do not read": all are rows of tags the tools read
  (`ABILITY`, `EQUIPMENT`) or tokens of them; no tool change was needed.
- B4 "if the box has that text": it has not (no d20 Modern SRD Product Identity list on the box).
- B5 "the false hit of the deity rule on a row named `None`": modern lists no `DEITY:` file, so the fix changes no
  modern record; the `None` rows are in 35e and 3e (and Pathfinder, so the fix stays in the lane).
- W2 "after every 20 books": the wide run had 13 books, so the status file was committed once.
- Not in the prompt but found: the hold reasons quoted the permission sentence and the designated term into the
  committed status file (B5, `8fe728e79d`); the writer's `SYSTEM_LANE_FOLDERS` did not list `3e` or `modern` (B1).

## Appendix: scratch scripts (not committed tools; run from the repo root)

- `crosstab.py <pcc> <folder>`: records by kind folder and by the `.pcc` tag of their source file (the `.pcc` line
  that lists the file); no tool module.
- `eye.py <folder> <n>`: n records per kind folder (every k-th file): name, description start, licence, source row
  start.
- `h4acc_modern.py`: `h4acc.py` of `35e-fix3.md` (appendix there), `startswith("35e_")` read as `"modern_"`.
- `w_modern.py <log.tsv>`: the wide-run driver (W1, W2): `w.py` of `35e-fix2.md` with `held_reason` =
  `book_lane.hold_reason` plus the id check, `SYSTEM = "modern"`, read before the run and after it.
- `w3check.py`: W3's `.COPY=` base, Product Identity, hold, status and `_mod` count checks (counts only).
- `holdcount_modern.py`: held `.pcc` per rule by `book_lane.hold_rules`, and the `unmarked_names` counts sorted.

- `silent2.py`, `count3.py`: verbatim from `35e-fix.md` (`git show origin/system/35e:docs/stc/system-lanes/35e-fix.md`,
  appendix), `silent2.py` with the header test of `35e-fix2.md`.
- `silent_ni.py <folder> [<id prefix>]`: for every own file (`book.json` `files.own`) whose tag, read from the `.pcc`
  line that lists it, is no object tag: its rows (first tab field not blank, not `#`, not `SOURCE*:`) against
  `book.json` `files.not_ingested[<path>].rows`; also counts own files of a tag it does not know. No tool module.

- `a3names.py <repo> [--tools] [--case] [--srdwords] [--names]`: the marked names of 35e, 3e and modern minus
  rules words (and SRD words), then the lines of `scripts/` (or the lane files) that hold one; prints counts and
  `file:line`, names only with `--names` (never pasted here).
- `a3scan.py <repo> [files]`: the same by the gate's `_norm` (case ignored), counts only.
- `a3replace.py <files>`: the fixed map of each real name to its invented one; prints the count of replacements per
  file (system_records 9, test_system_lane 31, test_system_records 83), then three `sed` lines for the lowercase
  `_` forms.

SYSTEM LANE modern: DONE
