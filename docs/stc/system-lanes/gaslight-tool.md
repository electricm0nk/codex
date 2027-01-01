# System lane receipt: gaslight (parked branch `system/gaslight`, not for merge)

Branch `system/gaslight` from `origin/tranche-50` (new). Pinned oracle PCGen `7f818006e3`; `PCGEN_REPO_DIR`,
`PCGEN_CORPUS_ROOT` set, `book_lane_data` on PATH (no crate change here). `$SCRATCH` is outside the repo. No held or
protected name is written here.

## Steps

- S1 done: `ddd49232f8`, the tools of `system/spycraft` `9f07fff766`, files only (`git diff --name-only
  origin/tranche-50...system/spycraft -- scripts crates docs/testing`: 17 files). The six unit files `138 passed`;
  `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`.
- S2 done: `2dd8be8c3a`; test `test_system_lane.py::SmallSystemEntries` (its `gaslight` row; red first `KeyError:
  'gaslight'`). Six unit files `138 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S3 done; one tool fix: `35bc599f40`, test `test_system_lane.py::TagHeadedRows` (red first: `unexpectedly None :
  {}`, no reason in `rows.not_units`). Six unit files `139 passed`; Pathfinder producer `--check` `OK ... books=23`.
- S4 done: the book is held. S5 done: `--todo` lists 0. S6 done: status `c68db04894`. S7: this receipt.

## S2

- Game mode: `grep -rh '^GAMEMODE:' "$PCGEN_CORPUS_ROOT/gaslight" | sort | uniq -c` `1 GAMEMODE:Gaslight`; folder
  `system/gameModes/Gaslight` exists.
- One book (`gaslight.pcc`, id `gaslight_players_guide_2nd`): no core (`core` left out of the entry).
- SRD: the MSRD: the `.pcc`'s `COPYRIGHT:` lines name the SRD, the MSRD and several d20 Modern books
  (`grep -h '^COPYRIGHT:' $(find "$PCGEN_CORPUS_ROOT/gaslight" -name '*.pcc') | cut -c1-70`).
- Entry `{"game_mode": "Gaslight", "srd": "modern/wizards_of_the_coast/msrd"}`; id prefix `gaslight_`.

## S3: trial and the tool fix

- First trial: `totals: books 1; green 0; yellow 0; red 1; pcgen 1907; held 1907; not written 0; todo 12; records
  1907`. My row rule (`python3 -I $SCRATCH/silent.py $SCRATCH/trial_gaslight gaslight_`): `rows 3083; silent rows 3`
  (`gaslight_abilities_companion.lst:7`, `:8`, `gaslight_deities.lst:4`). The tool's own counts had no trace of them.
- **Cause**: the three rows begin with their file's tag (`ABILITY:CATEGORY=<cat>|<key>.MOD`, twice, and
  `DEITY:<none>`). The enumeration takes any `CAPS:` first field as a header directive and drops it, counting it only
  in an internal disposition. **Fix**: in a system book, such a row that is no `SOURCE...:` header (and, as before,
  no `CLASS:` row or level line) is listed under `rows.not_units` reason `row headed by a tag (<TAG>:...): a row form
  the tools do not read, not ingested` and counted in a todo line. **Decision**: count, not teach: whether PCGen
  reads a tag-prefixed `.MOD` row as a `.MOD` of the key is not settled by the data here; the book is held, so no
  record would use it.
- Reach of the fix on the other lanes: `silent.py` over the committed records of `system/modern` (15 books), `system/3e`
  (10) and `system/35e` (62), from `git archive` copies: silent rows 0, 0 and 1 (`35e_rsrd_psionics`,
  `35e/wizards_of_the_coast/rsrd/psionics/rsrd_spells.lst:460`, a row whose key ends `.MOD.MOD`; not a tag-headed row,
  not this fix; reported, not touched). So no committed modern, 3e or 35e book would change by this fix.
- Trial after the fix: `totals: books 1; green 0; yellow 0; red 1; pcgen 1907; held 1907; not written 0; todo 13;
  records 1907`; `silent.py`: `books 1; rows 3083; silent rows 0; not_ingested files whose count differs 0`;
  `rows.not_units` tag-headed 3.
- Kinds not read (counted `files.not_ingested` rows, `python3 -c` over `book.json`): ABILITYCATEGORY 96, SIZE 85,
  WEAPONPROF 62, COMPANIONMOD 23, DATACONTROL 20, KIT 9, ARMORPROF 4, SHIELDPROF 4, STAT 6, SAVE 3; total 312. Rows
  of a read tag in a form the tools do not read: 3 (above). `.pcc` rule lines 8 (`ALLOWDUPES`, `HIDETYPE`, `OPTION`).

## S4, S5: holds and books

`awk -F' [|] ' '/^[|] gaslight_/{print $1, $12}' docs/stc/system-lanes/gaslight-status.md`: `gaslight_players_guide_2nd
many unmarked names (420)`. Per reason: **many unmarked names 1**. Committed 0, held 1, red 0. No hand list.

## S6

Status `python3 scripts/system_lane_status.py gaslight`. **Totals line: `pcc 1; books 1 (open 1); campaigns 0;
homebrew 0; other game mode 0; folders on branch 0; done 0; held 1; check green 0; check yellow 0; check red 0;
records 0`.** `find data/corpus -maxdepth 1 -name 'gaslight_*' | wc -l` 0: every S6 check is over 0 books and so
empty.

## What is not covered (AGENTS.md rule 7)

- The tag-headed rule names any `CAPS:` first field but `SOURCE...:`, `CLASS:` and digits; a header directive of
  another name in an object file (if PCGen has one) is now named as not ingested (the safe side).
- The name screen counts against MSRD words; ordinary capitalised English counts too (upper bound).
- No record committed: the S6 checks prove nothing about record content.

## Todo

1. The book is held; operator ruling needed.
2. Tag-headed `.MOD` rows: if the book is ever committed, decide whether they merge (PCGen behaviour to check).
3. `system/35e`: 1 silent row by my rule (`35e_rsrd_psionics`, the `.MOD.MOD` row above); not this lane's branch.

## Open questions for the operator

1. Keep the setting held whatever the threshold?

SYSTEM LANE gaslight: DONE
