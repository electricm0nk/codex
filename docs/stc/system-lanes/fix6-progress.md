# Fix lane 6: progress (one line per fix: done, stopped or open)

Start again rule: go on from the first line that is not `done`. Pinned PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). No name that PCGen flags is written here.

- G1: done (tool 39565fb104: `system_records.PLURAL_RE`, `plural_ok`, `_name_regex`, `_file_needs_rename`,
  `book_lane._gate_pattern`; test `PluralOfFlaggedName`, red before, green after). The gate over every committed
  book of the 8 branches with books (scratch `gatesweep.py`: `book_lane.pi_gate` of each folder whose book.json names
  a system): with the tools before G1 0 hits, with the G1 tools 3 hits in 2 books (3e_codexarcanis 1: the template of
  codexarcanis_templates.lst line 74, SAB token; sagaborn_rpg_sagaborn 2: the spell of srs_spells.lst line 41, its
  file name and its record); both written again, after: 0 hits. Heads: system/3e a4f00126c2 (1 record, book.json,
  LICENSE.json: records_redacted 141 -> 142), system/sagaborn_rpg 1bca215fc1 (the record, its file renamed)
- G2: done (tool 8baf84e591: (a) `book_lane.SYSTEM_PI_SOURCE`, written by `system_license_texts`; (b)
  `system_lane.text_section_15`, `section_15_parts`, LICENSE.json `section_15_sources`, the `license` command writes
  `section_15` again from the corpus; test `Fix6LicenceFields`, red before, green after). Rule of (b): every `*.txt`
  of the `.pcc`'s folder with a `15 COPYRIGHT NOTICE` heading; its entries (a wrapped line joined when the line
  before ends with no closing mark and no blank line is between) up to the first entry that names no year; an entry
  is added when no line before holds it (letters and digits compared). Limit: entries wrapped with no closing mark
  between them are carried as one element (35e_book_2_outcastia_players_guide, among others: the text is whole,
  the split coarser). LICENSE.json written again for every committed system book, only that file
  (`git status --short -- data/corpus | grep -vc LICENSE.json`: 0 on each branch): modern 42 (1ec631a5d4), 35e 75
  (c1bd65bf91), 3e 64 (83ff6f2548), deadlands 5 (386116f02d), darwins_world_2 2 (af4a010ac3), sidewinder 2
  (2dee5c486b), gaslight 1 (866977ed20), sagaborn_rpg 1 (46f88ddb46). Books that gain Section 15 lines: 98, 155
  lines (scratch `s15new.py`: `system_lane.section_15_parts` of each book): modern 26, 35e 22, 3e 40, deadlands 5,
  darwins_world_2 2, sidewinder 2, gaslight 1; 35e_monster_manual_2 gains 1 (the SRD line of its ogl.txt). No added
  line holds a flagged name (the command prints one; it printed none); the gate over every book after: 0 hits.
  Incident: the 8 commit messages were written through an unquoted heredoc (retro `unquoted-heredoc`).
- G3: done (tool c2b6c1ede7: race rule `d20` in `system_lane.SYSTEMS` for 35e, 3e, sagaborn_rpg and
  `book_inventory_producer.is_monster_race_row`, `MOD_CATEGORY_HEAD`, `book_lane.mod_rows_without_twins`; test
  `Fix6Kinds`, red before, green after; the F6 tests that held 3e without a rule follow the ruling). Rule `d20`: a
  RACE row is a monster when it names MONSTERCLASS; else a race when it names FAVCLASS; with neither, a race when
  its TYPE has a PC segment or it names LEVELADJUSTMENT, else a monster when it has CR. Every committed book of the
  8 branches with books run again (scratch `rewrite.sh`, files whose diff is only a time stamp restored; 192 books,
  lane check green 2, yellow 190; gate after: 0 hits); moves by `git status --short -uall -- data/corpus` before
  each commit. (a) 3e monster_generic -> race_generic 43 (3e_srdmonsters 19, 3e_mythicraces 18, 3e_faeries 5,
  3e_srdpsionics 1); by the same rule race_generic -> monster_generic 2 rows with MONSTERCLASS and FAVCLASS and no
  CR (3e_guardian, 3e_slayerscent: the 35e row of the same creature is a monster; this answers the question of
  35e-fix5.md), 3e_starfarershb 1 race .MOD row monster_mod -> race_mod. (b) sagaborn_rpg_sagaborn srs_races.lst
  line 13 race_generic -> monster_generic, with its 2 `.COPY=` rows. (c) the 8 rows read: the 7 half-dragon rows
  of the outcastia race file (lines 19 to 25) carry LEVELADJUSTMENT, player options, kept as races; 35e_nuisances
  race file line 12 (a Fine creature, CR, no LEVELADJUSTMENT) back to monster_generic; 35e-fix5.md corrected.
  (d) modern_covert_hero 4 feat_mod -> ability_mod; by the same rule a `.MOD` row headed `CATEGORY=FEAT|` in an
  abilities file goes ability_mod -> feat_mod: modern_bnr2 41, modern_moderndispatch115 9, 35e_quintranger 8,
  35e_shadows_of_shinobi 3, 3e_against_the_shadow 11, 3e_stone 8, 3e_sorcerysteam 1 (their targets are feats).
  (e) exact twin `.MOD` rows named in `rows.not_units` ('exact twin of an earlier row'), no second record:
  35e_book_2_outcastia_players_guide 18, 35e_rsrd_epic 12, 35e_slayersamazons 1, and 35e_quintranger 1 (two of its
  rows became twins once filed in one kind by (d)). Heads: system/35e 682856ef8f, system/3e 3a487a6563,
  system/modern 1870b481c1, system/sagaborn_rpg 19fe9759c6; deadlands, darwins_world_2, sidewinder, gaslight no
  change
- after the fixes: done (tool files of system/modern copied to the 10 other branches, one commit each; the trees
  `scripts`, `crates`, `docs/testing` are the same on all 11 (`git rev-parse origin/system/<S>:scripts`); status run
  per branch with `book_lane_data` on PATH, changed and committed on 35e only (records 25964 -> 25932, the 32 exact
  twin `.MOD` rows); unit tests of the changed files 185 passed (with `book_lane_data` on PATH),
  `python3 scripts/test_inventory.py check` ok, no Rust file changed; receipt `docs/stc/system-lanes/<S>-fix6.md`
  on each of the 11 branches)

FIX LANE 6: DONE
