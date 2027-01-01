# System lane receipt: 5e (parked branch `system/5e`, not for merge)

Branch `system/5e` from `origin/tranche-50` (new). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`,
`PCGEN_CORPUS_ROOT` set, `book_lane_data` on PATH (no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `56ee433e1e`, the tools of `system/sagaborn_rpg` `a59733b221`, files only (`git diff --name-only
  origin/tranche-50...system/sagaborn_rpg -- scripts crates docs/testing`: 17 files). The six unit files `139
  passed`; `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `d84672c015`; test `test_system_lane.py::SmallSystemEntries` (its `5e` row; red first `KeyError: '5e'`).
  Six unit files `139 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S4 (open rule) done: `c1ed6fc00a`; test `test_system_lane.py::OpenByOglText` (3; red first `no attribute
  'open_basis'` and `False is not true`). Six unit files `142 passed`; producer `--check` OK.
- S4 (terms) done: `8be0d0efe9`; test `test_system_lane.py::SystemTermSections` (2; red first `IndexError` and
  `0 != 9`, then `0 != 8` after one term was found shared, below). Six unit files `144 passed`; producer `--check` OK.
- S3 done (trial below). S5 done: `--todo` lists 0. S6 done: status `846a126ca9`. S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/5e" | sort | uniq -c` `1 GAMEMODE:5e` (the universal rules
  `.pcc` has it commented out: `#GAMEMODE:5e`); folder `system/gameModes/5e` exists.
- 5e is its own open SRD: `core` = `5e/wizards_of_the_coast/srd5` (as 35e, 3e, modern: its rows are the rules words;
  the SRD book is never counted by `many unmarked names`). The universal rules `.pcc` stands beside it and is loaded
  by the SRD `.pcc` (`PCC:../universal_rules/_universal_rules.pcc`). Entry `{"game_mode": "5e", "core":
  "5e/wizards_of_the_coast/srd5"}`; ids `5e_system_reference_document_5_0`, `5e_universal_rules`.

## S4: open content and the terms

- Neither `.pcc` has an `ISOGL:` line (`grep -c '^ISOGL' <both>` 0, 0) or an OGL block (no `COPYRIGHT:` names the
  Open Game License; the SRD `.pcc` has `#INFOTEXT:OGL.txt` commented). The tool called both not open.
- **Rule (prompt S4), `system_lane.open_basis`**: with no `ISOGL:` line a `.pcc` is open when a `COPYRIGHT:` line
  names the OGL (`OGL block in its .pcc`) or a `.txt` in its own folder holds the licence title (`OGL text in its own
  folder: <file>`). Result (`python3 -c` with `open_basis` per `.pcc`): **SRD book: open, by the OGL text in its own
  folder (`5e/wizards_of_the_coast/srd5/OGL.txt`, line 46 the licence title); universal rules book: not open** (its
  folder holds only the `.pcc`: `ls`; no block). Reach over every `.pcc` of the 11 systems: only the SRD book changes
  (35e 142, 3e 86, modern 55 `.pcc`: 0 change).
- **Terms**: the folder's legal text is `OGL.txt` lines 1 to 45 (`sed -n 1,45p`): its Product Identity list is lines
  14 to 39, the very text the shared list was taken from (3e B3). Every monster, plane and place term of it is in
  the shared list already (`grep -ic` for each); B3 left out the trademarks and book titles. Added for 5e only, in a
  section `#! system: 5e` of `scripts/srd_pi_terms.txt` (header marks it: from the text on the box): **8** trademarks
  and titles. Found shared already and not added twice: 1 (the test caught it). Left out (header): the publisher's
  name (each 5e `.pcc` holds it in its `COPYRIGHT:` lines, kept verbatim), `d20` alone (a die in rules text), one
  place word (as B3). Checks (`python3` with `rules_words(<corpus>, "5e")` and `book_lane._norm` over the 5e own rows
  and `COPYRIGHT:` lines): 0 of the 8 a rules word; 0 in a `COPYRIGHT:` line; 2 of them stand in 4 DESC rows of the
  SRD book (`srd5_abilities.lst:91`, `srd5_abilities_class.lst:459`, `:552`, `:963`), which a run now redacts.
  `srd_pi_terms(system)` gives the shared terms plus the system's; `split_pi` and `book_lane` pass the book's system.
  No other system's terms change (`srd_pi_terms("35e")` equals the shared list: test).

## S3: trial

`python3 scripts/system_lane_trial.py 5e --out $SCRATCH/trial_5e --keep` (after S4): `totals: books 1; green 0;
yellow 0; red 1; pcgen 3172; held 3171; not written 1; todo 14; records 3171` (the universal rules book is not open,
so not a trial book). Red for a hold: `needs held book 5e_universal_rules (not open content ...; many unmarked
names (2))`; and 1 unit not written: an equipment row named like the manifest (`srd5_equip.lst:42`), a todo line of
`book.json` (`kinds.equipment.excluded`), not silent. My row rule (`python3 -I $SCRATCH/silent.py $SCRATCH/trial_5e
5e_`): `rows 5740; silent rows 1` (that row: my rule does not read `kinds.*.excluded`); 0 rows with no trace.

Kinds not read (`book.json` todo lines): KIT 508 (2 files), ABILITYCATEGORY 155, BIOSET 39, WEAPONPROF 38,
DATACONTROL 26, SIZE 24, ALIGNMENT 12, ARMORPROF 12, SAVE 6, STAT 6, COMPANIONMOD 3, SHIELDPROF 1; total 830.

## S4, S5: holds and books

`awk -F' [|] ' '/^[|] 5e_/{print $1, $5, $12}' docs/stc/system-lanes/5e-status.md`:
- `5e_system_reference_document_5_0` open yes: needs held book `5e_universal_rules`.
- `5e_universal_rules` open no: not open content; many unmarked names (2).
Per reason: **not open content 1, many unmarked names 1, needs held book 1**. Committed 0, held 2, red 0. No hand
list. (The reason text `not open content (ISOGL:NO, or no ISOGL: line and no Open Game License line)` does not name
the new OGL-text case; todo 3.)

## S6

Status `python3 scripts/system_lane_status.py 5e`. **Totals line: `pcc 2; books 2 (open 1); campaigns 0; homebrew 0;
other game mode 0; folders on branch 0; done 0; held 2; check green 0; check yellow 0; check red 0; records 0`.**
`find data/corpus -maxdepth 1 -name '5e_*' | wc -l` 0: every S6 check is over 0 books and so empty.

## What is not covered (AGENTS.md rule 7)

- The open rule reads `.txt` files of the `.pcc`'s own folder for the licence title; a licence in another file type
  or a parent folder is not read (the safe side).
- The 5e term section is taken from the one legal text on the box (SRD 5.0); the `.pcc` calls the book SRD 5.1,
  whose legal text is not on the box.
- The universal rules book's 2 unmarked names are counted against SRD 5 words; it owns 3 files.
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. Both books held: the SRD book only through its need of the universal rules book. Operator ruling: is the
   universal rules book open (it ships beside the SRD and is loaded by it, but its folder has no licence text)?
2. The equipment row named like the manifest file is not written (`srd5_equip.lst:42`): the writer's file name rule.
3. The `not open content` reason text should name the OGL-text rule too.

## Open questions for the operator

1. Rule the universal rules book open (as part of the SRD release) or keep it held? With it open, the SRD book is
   held by nothing but would still be red for the unit not written (todo 2).
2. The 8 trademarks and titles: right to redact them in 5e records (4 DESC rows hold 2 of them)?

SYSTEM LANE 5e: DONE
