# Fix lane receipt: modern (parked branch `system/modern`, not for merge)

Branch `system/modern` (`git checkout -B system/modern origin/system/modern`, head before this lane `9ebc3f72e2`).
Pinned oracle: PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). Commands assume
`export PCGEN_REPO_DIR=<pcgen checkout> PCGEN_CORPUS_ROOT=<pcgen checkout>/data`, `book_lane_data` on PATH (built once
with `RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build --locked --release -p codex-ingest --bin book_lane_data`; no
change to the crate in this lane). No held or protected name is written in this file (the repo is public).
`docs/stc/stc-50-system-lanes-handoff.md` is not on `origin/tranche-50` (`git show` says it does not exist), as the
earlier lanes found; not read.

## Steps

- M1 done: `19aaf5309b`, test `scripts/tests/test_system_records.py::M1DerivedSingleValueTokens` (3).
- M2 done: `f65b437e70`, test `scripts/tests/test_system_lane.py::ModernRaceRule` (4).
- M3 done: `e95f314647`, test `scripts/tests/test_system_lane.py::FixedTermEndings` (2).
- M4 done: 5 books committed again (`a3190e9c65`, `a14b102b1c`, `1e48d6b827`, `c7992fc240`, `0a5505d82b`), 10 books
  unchanged, 0 red, 0 held; status file unchanged (no commit: `git status --porcelain` empty after
  `python3 scripts/system_lane_status.py modern`).
- M5 done: counts below; nothing written to `system/35e` or `system/3e`.

## M1: single-value tokens from the PCGen source

- Checked first: `python3 -c` over `data/corpus/modern_arcanacreatures/monster_generic/ogre_shadowkind.json`
  `data.effective_tokens`: `{'RACETYPE': 2, 'CR': 2}`. The `.MOD` row the record lists in `data.mods` is
  `arcanacreatures_races_mods.lst` line **11** (the prompt said 12; `sed -n 12p` of that file prints an empty line).
- **Derivation** (in time, no hand list needed): `python3 scripts/derive_single_value_tokens.py` reads every token
  class under `$PCGEN_REPO_DIR/code/src/java/plugin/lsttokens` (its top folder, tag `*`, and the folders of the object
  kinds: ability, deity, domain, equipment, equipmentmodifier, pcclass, race, skill, spell, template, weaponprof,
  companionmod). Rule (its docstring): the name `getTokenName()` returns; single when the class stores with `put(` on
  an `ObjectKey`, `StringKey`, `IntegerKey` or `FormulaKey` (or extends `AbstractIntToken`, `AbstractStringToken`,
  `AbstractYesNoToken`, `AbstractStringStoringToken`, which do, checked by `grep -n put` in those four files) and
  stores no other way; many when it uses `addToList`/`addToListFor`/`addToMap`/`putToMap` or a `ListKey`, `MapKey`,
  `FactKey`, `FactSetKey`; a class with both or neither is not single. Output `scripts/single_value_tokens.tsv`,
  125 (tag, token) rows (`grep -vc '^#' scripts/single_value_tokens.tsv`), header names the command;
  `python3 scripts/derive_single_value_tokens.py --check` prints `ok`.
- The prompt's hand list against the derivation: CR, RACETYPE, HANDS, LEGS, LEVELADJUSTMENT, HITDIE (RACE and
  TEMPLATE), XTRASKILLPTSPERLVL (RACE), ALIGN (DEITY), COST (ABILITY, EQUIPMENT, EQUIPMOD, SPELL), SOURCELONG,
  SOURCESHORT, SOURCEWEB, OUTPUTNAME, KEY, SORTKEY (every tag) are single. **STARTFEATS is not**: `race/StartfeatsToken.java:73`
  stores with `addToList(race, ListKey.BONUS, ...)`, so a second value adds a bonus; the derivation is followed.
  The H7 hand list (`SOURCEPAGE, SIZE, FACE, REACH, COST, WT, TARGETAREA, RANGE, MOVE`) is kept for every tag beside
  the derived rows: FACE (`race/FaceToken.java`, a modifier) and MOVE (`MoveLst.java:72`, `addToList`) are not
  single by the rule (open question 1).
- Tool: `system_records.single_value_rows()` reads the file; `is_single_value(key, tag)` = H7 or `*` or the row's
  tag; `apply_mod(tokens, mod_tokens, tag)`; the three callers pass the row's `.pcc` tag.
- Red first: `TypeError: apply_mod() got an unexpected keyword argument 'tag'` (2) and `AttributeError: ... no
  attribute 'single_value_rows'`. Tests: a RACE `.MOD` row replaces CR and RACETYPE and adds TYPE; CR in an ABILITY
  row adds; KEY (global) replaces; the file holds the derived rows and its header the command.

## M2: modern race rows

- Checked first: scratch `races.py` (appendix) over every record of `monster_generic/` and `race_generic/` of the 15
  books, reading its source row: 25 rows with `CR:` and no `MONSTERCLASS:` in `monster_generic` (20 of
  `arcanacreatures_races.lst`, 4 of `futurerobots_races.lst`, 1 `modernbasics_race_human.lst`), 54 rows with
  `MONSTERCLASS:` and no `CR:` in `race_generic` (45 `futurerobots_races.lst`, 9 `moderncreatures_races.lst`), as
  the reviewer said.
- **The rule (modern only)**: a RACE row is a monster when it names a `MONSTERCLASS:`, else a race. From the data:
  every one of the 25 playable races (TYPE/RACETYPE Humanoid, Outsider, Dragon or Construct.Robot; level adjustment
  where given; `FAVCLASS:HIGHESTLEVELCLASS` on the human) has no `MONSTERCLASS:`; every creature row and frame has one
  (347 with CR, 54 without). TYPE, RACETYPE and the file do not split them (Humanoid and Construct rows stand on both
  sides in the same file). `.COPY=` rows keep the kind of their base (`copy_kinds`, unchanged).
- Tool: `system_lane.SYSTEMS["modern"]["race_rule"] = "monsterclass"`; `book_inventory_producer.race_rule_of(book)`
  (by the id prefix), `is_monster_race_row`, used by `refine_kind` and by `book_name_sets` (the monster race names
  that sort `race_trait`/`monster_ability` rows), so both read one rule. 35e, 3e, Pathfinder, Starfinder have no
  `race_rule` and keep the CR rule.
- Red first: `TypeError: refine_kind() got an unexpected keyword argument 'race_rule'`, `book_name_sets() ...
  'race_rule'`, `AssertionError: None != 'monsterclass'`. `SystemModern::test_the_entry` (exact entry) was updated
  for the new key.
- After M4, same script: `monster_generic` 347 MONSTERCLASS+CR, 54 MONSTERCLASS no CR, 3 neither (the 3 `.COPY=`
  rows of monsters); `race_generic` 25 CR no MONSTERCLASS, 3 neither. 0 ability records moved between kinds (the
  changed files per book, `git diff --stat -I'"ingested_at"'`, are race records, the two language records, the 3
  copies and the book files only).

## M3: endings of the fixed terms

- Checked first: the term of `scripts/srd_pi_terms.txt` line 43 with `n`: `git grep -li -E '<term with any mark>n'
  -- 'data/corpus/modern_*'` 3 files: 2 `modern_arcanabasics/language/` records, 1
  `modern_arcanacreatures/monster_generic/` record (a token value). (A literal `git grep -i "<term>n"` finds 0: the
  data writes another mark between the words.)
- Tool: `system_records.TERM_ENDINGS = ("n", "s", "es", "'s")`, `term_forms(term)`, `srd_pi_term_forms()`; the forms
  join the names `split_pi` gives (so they are redacted in records and file names and the gate is red on one left);
  `book_lane` counts them apart from the book's own names; `book.json` `license.srd_pi_terms` still counts the 74
  terms. Forms: 361 (`python3 -c` with `len(srd_pi_term_forms())`); of them rules words of 35e, 3e, modern 0, 0, 0;
  SRD words 0, 1, 0 (the 3e one is not on this branch's data).
- Red first: `AttributeError: ... no attribute 'term_forms'` and the record file of a planted `<term>n` row not
  renamed. Tests: the forms; for each of `n`, `s`, `es` a planted row is redacted in every file and path, the gate is
  green, and the form planted in a description turns it red. (`'s` was already matched: the gate's `_norm` splits it.)

## M4: run again

- Driver `python3 $SCRATCH/rerun.py modern <15 ids>` (appendix): `run --again`, `check`, hold reason before and after.
  All 15: run 0, check 0 (yellow), hold none before and after.
- A run writes `ingested_at` into every record, so `git status` showed every file changed. Real changes:
  `git diff --stat -I'"ingested_at"' -- data/corpus/<id>` plus new and deleted files: 5 books; the 10 others
  differ only in `ingested_at` and were restored (`git checkout -- data/corpus/<id>`; not committed).
  - `modern_arcanabasics` (M3): 2 language records renamed and redacted, `records_redacted` 0 -> 2.
  - `modern_arcanacreatures` (M1, M2, M3): 20 races `monster_generic` -> `race_generic`; the ogre and the 2 other
    `.COPY=` copies of that file hold one CR and one RACETYPE; the token with the term form redacted.
  - `modern_futurerobots` (M2): 45 frames -> `monster_generic`, 4 races -> `race_generic`.
  - `modern_modernbasics` (M2): the human -> `race_generic/human.json`; `book.json` kinds monster 22, race 1.
  - `modern_moderncreatures` (M2): 9 frames -> `monster_generic`.
  The 5 commits were pushed together (one push after the fifth, not one per commit).
- Status: `python3 scripts/system_lane_status.py modern`: no change to the file. Totals line: `pcc 55; books 52
  (open 52); campaigns 3; homebrew 0; other game mode 0; folders on branch 15; done 15; held 37; check green 0;
  check yellow 15; check red 0; records 5520`.
- Checks (each command, then what it printed):
  - 0 two values and 0 term hits: `python3 -I $SCRATCH/chk.py . modern_ --single scripts/single_value_tokens.tsv`
    (appendix; imports no tool module): `books 15; records 5520; records with two values for a single-value token 0
    (keys {}); records with a fixed term bare 0; with only an ending form 0`. The same over the branch before this
    lane (`git archive origin/system/modern@9ebc3f72e2`): `two values ... 1 (keys {'RACETYPE': 1, 'CR': 1}); ... bare
    0; with only an ending form 3`.
  - Human of the core book: `ls data/corpus/modern_modernbasics/race_generic/` `human.json`;
    `ls data/corpus/modern_modernbasics/monster_generic/human.json` no such file.
  - The gate of the tool: every `check` above exit 0.
- Tool tests after M3: `python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
  scripts/tests/test_system_lane_no_protected_names.py -q` `134 passed`; Pathfinder and Starfinder:
  `python3 scripts/book_inventory_producer.py --check --out docs/work-inventory.pathfinder-1e-added.json`
  `OK docs/work-inventory.pathfinder-1e-added.json books=23` (after M1, M2 and M3). No new test file (inventory rows
  unchanged).

## M5: what M1 and M3 would change on system/35e and system/3e (counts only, nothing written there)

Scratch: `git archive origin/system/<b> data/corpus | tar -x -C $SCRATCH/arch_<b>`.
- M1, merged records only (`data.effective_tokens`, a token twice that is single by the derived file for the
  record's tag and not in H7): `python3 -I $SCRATCH/m5.py $SCRATCH/arch_<b> <b>_ scripts/single_value_tokens.tsv`:
  - 35e: 38 records (MONSTERCLASS 37, SORTKEY 17, TEMPDESC 1; `35e_clash_of_arms_cavalry` 20, `35e_rsrd_epic` 17,
    `35e_rsrd_basics` 1).
  - 3e: 0.
  Over all tokens of all records (raw rows too, any single token, H7 included), `chk.py --single`: 35e 61 records
  (MONSTERCLASS 37, SORTKEY 23, SOURCEPAGE 9, STACK 7, MULT 1, DAMAGE 1, TEMPDESC 1), 3e 0. A record with a token
  twice in its own row is not a `.MOD` effect; M1 changes only merges.
- M3, `chk.py` with this branch's term file: 35e records holding only an ending form 0, 3e 0. (35e: 8 records hold
  a bare fixed term; `system/35e` has no term file, `git show origin/system/35e:scripts/srd_pi_terms.txt` fails, so
  that is the term list itself, not M3.)

## What is not covered (AGENTS.md rule 7)

- M1: the derivation reads token classes by text patterns, not by compiling: a class that stores through a helper
  of another class is "neither" and not single; sub-tokens (`CHOOSE:`, `ADD:` ...) and tokens of folders outside the
  list are not read. A token twice inside one row is not touched (only merges replace).
- M2: the rule is shown on the 15 committed books (432 race-folder records) and on the row shapes of the MSRD; the
  37 held third-party books were not run.
- M3: the endings are a fixed set; other inflections (`-ian`, `-ish`) or a term glued to another word are not found.
- M5 is a scratch count over committed records; no 35e or 3e book was run again.

## Todo

1. Bring M1 (derived list), M3 (term forms) and a term file to `system/35e` and `system/3e` when the operator rules
   (M5 counts above).

## Open questions for the operator

1. FACE and MOVE stay single by the H7 ruling, though the derivation says many (MOVE adds a movement entry in
   PCGen). Keep H7 or follow the derivation?
2. STARTFEATS is many by the derivation (it adds a bonus), against the prompt's hand list. Right?

## Appendix: scratch scripts (not committed; `$SCRATCH` is a scratch folder outside the repo)

- `races.py`: every record of `monster_generic/`, `race_generic/` under `data/corpus/modern_*` with its source row's
  TYPE, RACETYPE, MONSTERCLASS, FAVCLASS, LEVELADJUSTMENT, CR.
- `rerun.py <system> <id>...`: `book_lane.py run --again`, `check`, `book_lane.hold_reason` before and after.
- `chk.py <root> <prefix> [--terms f] [--single tsv]`: own matcher (lowercase words, the term's words in a row, its
  last word bare or with `n`/`s`/`es`) over every record string but path fields and the record's path; two values by
  the tsv and the kind folder's tag. Imports no tool module.
- `m5.py <root> <prefix> <tsv>`: merged records with a newly single token twice.

FIX LANE modern: DONE
