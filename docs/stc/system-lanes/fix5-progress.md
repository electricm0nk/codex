# Fix lane 5: progress (one line per fix: done, stopped or open)

Start again rule: go on from the first line that is not `done`. Pinned PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`).

- F1 a: done (tool 68d620443d: `system_records.infotext_needed_pccs`, test `InfotextRequiresNeed`; modern_bnc off
  system/modern ec46b703a4; on the private-repo list as `need modern_blood_and_secrets` (through its INFOTEXT need
  modern_modernmilitary); every committed book of every system read with the rule
  (`git ls-tree --name-only origin/system/<S> data/corpus/`, 193 books): 10 gain an INFOTEXT need, only modern_bnc
  is held by it; the other 9 have 0 gate hits (`book_lane.pi_gate`))
- F1 b: done (tool 8a3ec8723d: `book_lane.permission_file_places`, test `PermissionFileHold`; 3e_montecookweb off
  system/3e ec56263ddb, on `3e-private-repo.tsv` as own (`montecookweb.pcc:30 (permission file ...)`); all 299 `.pcc`
  of the 11 systems read with the rule (scratch sweep of `permission_file_places` over every `.pcc` under each system
  folder): 6 books have a permission file, 5 were already private-repo books (35e 2, 3e 3, each `ISLICENSED:YES`),
  only 3e_montecookweb was committed; a hold sweep (`book_lane.hold_reason` of every committed book, hand list of
  35e read) holds no other committed book)
- F2: done (tools dc2c91dc4e and its refinement on system/modern: `system_records.redact_glued_record`,
  `glued_key`, `book_variables`; the gate counts glued hits, `book_lane._gate_glued`; test `GluedFlaggedNames`).
  The gate over every committed book (scratch `gatesweep.py`: `book_lane.pi_gate` of each folder) before the
  rewrite: 3e_against_the_shadow 4 glued values in 2 records, 3e_codexarcanis 9 values in 9 records (the brief said
  8 records), 3e_mythicraces 4 values in 1 record (found by the new count), no other book; after the rewrite
  (system/3e d01ed849af) 0 hits. An ordinary word that holds a flagged name's letters is not a formula word and is
  kept (the first sweep counted 8 such words in 35e_book_2_outcastia_players_guide).
- F3: done (tool 10612dcc5f: `system_records.own_name_tokens` in place of `pi_scrub.scrub_name_pi_tokens` for a
  system book, `finish_tokens` hides a description only for `DESCISPI:YES`; test `OwnNameOnlyInItsTokens`).
  Books run again: every committed system book with a token or description that is the marker alone (scratch
  `f3cand.py` over the 8 branches with books): 35e_eclipse, 35e_practical_enchanter, 3e_codexarcanis, 3e_mythicraces,
  3e_pathshadow, 3e_worldrules, sagaborn_rpg_sagaborn. Changed: 3e_codexarcanis 4 records (FACT, TEMPLATE, SAB, AUTO;
  a second AUTO is the name alone and stays the marker), 3e_mythicraces 1 (its DESC is the flagged name alone: it
  stays hidden; completeness and pi_field now say so), 3e_pathshadow book.json (a need is now `held:`),
  35e_practical_enchanter 1 ABILITY token, sagaborn_rpg_sagaborn the spell of srs_spells.lst line 217 (DESC and
  description back, the name hidden); 35e_eclipse and 3e_worldrules no change. 3e_montecookweb is off (F1 b).
  Heads: system/3e (F3 commit after d01ed849af), system/35e c7c6733d9d, system/sagaborn_rpg 45050f7be3.
- F4: done (1dfd9fa9b4: Rust `book_lane_data` `member_tags_for` screens only Pathfinder and Starfinder books, test
  `a_system_book_keeps_its_member_tags_and_pathfinder_keeps_the_screen`
  (`cargo test --locked -p codex-ingest --bin book_lane_data`: 2 passed); `pi_scrub.scrub_name_pi_tokens` is replaced
  for a system book by `system_records.own_name_tokens` (F3), test `NoFixedListInOwnNameTokens` (red on the tools
  of 10612dcc5f^, green now; Pathfinder's call still hides the token). No committed system book holds a screened
  member tag (`grep -rl codex_named_unit_term_ data/corpus/<system>_*/` on the 8 branches with books: none), so no
  book changes; the books the own-name scrub touched were run again in F3)
- F5: done (tool 86f5cb6c9d: `book_lane.SYSTEM_PI_NOTE`, `SYSTEM_POLICY`, `system_license_texts`, command
  `book_lane.py license --id <book>`; test `SystemLicenseText`). LICENSE.json written again for every committed
  system book, only that file (`git status --short -- data/corpus | grep -vc LICENSE.json`: 0 on each branch): modern
  42 (0f5dcee412), 35e 74 (861c36e0e4), 3e 64 (c617eb5760), deadlands 5 (d61bc7ba16), darwins_world_2 2
  (3c9131a870), sidewinder 2 (c6b7a0b3f8), gaslight 1 (b5fc9eeaab), sagaborn_rpg 1 (1d4d001843); counts:
  `ls data/corpus | grep -c '^<S>_'` on each branch
- F6: done (tool 1e2e01e5d8: `SYSTEMS['35e']` race_rule monsterclass, `book_inventory_producer.filed_by_category`,
  `OCCUPATION_CATEGORIES`, `twin_text`, the family twin pass; test `Fix5Kinds`). (a) 3e left as it is: its 2 RACE rows
  with MONSTERCLASS and no CR carry FAVCLASS (player races; `Fix5Kinds.test_a_the_two_3e_rows_are_player_races`
  reads them from the pinned data). Every committed book of the 8 branches with books run again (scratch
  `rewrite.sh`, timestamp-only files kept); moves by `git status --short -uall -- data/corpus` before each commit:
  35e race_generic -> monster_generic 119 (rsrd_monsters 85, rsrd_epic 17, rsrd_psionics 16, slayerscent 1) and,
  by the same rule, monster_generic -> race_generic 25 (a RACE row with CR and FAVCLASS and no MONSTERCLASS:
  outcastia 12, rsrd_monsters 7, murchadslegacy 2, mazeminotaur, nuisances, rsrd_psionics, swarmstirges 1 each) and
  ogc_psicrystal_hitdice race_mod -> monster_mod 15; (b) feat_generic -> ability: 3e 577 (pathshadow 488, of which
  31 exact twins of a class_feature_generic record are dropped and named, so 457 written; starfarershb 42, midnight
  38, mythicraces 5, cityworks 4), 35e 62 (nuisances 60, ogc_psicrystal_hitdice 2), modern 100 (futuremutations 72,
  arcanabasics 23, covert_hero 5), sidewinder 8, deadlands 4; (c) darwins_world_2 race_trait_generic -> ability 163
  (152 Starting Occupation, 11 Background); (d) 35e_rsrd_basics 11 exact twins dropped and named (`rows.not_units`
  'exact twin of an earlier row': 0 -> 11). Heads: modern b2bdf9812c, 35e e789b01366, 3e 0724b63eaf, deadlands
  1b5b18c612, darwins_world_2 04a530dd44, sidewinder f32e4edec2; gaslight and sagaborn_rpg no change
- F7: done (rerun.md open question replaced by the true list of books held only as pi_review (7: 35e 4, 3e 2,
  spycraft 1) and its command; 35e-rerun.md, 3e-rerun.md the same; the 14 books all carry ISLICENSED:YES (checked:
  `own_hold_rules` of every 35e and 3e `.pcc` with a LICENSE-line reason: 11 and 3, each with ISLICENSED:YES);
  rerun-progress.md spycraft head 4c5e41f2d0; artwork exception for INFOTEXT:/LICENSE: 407a17fa4c, a test shows no
  real book changes its hold state; guard test reads the flags of all 11 systems 0e343e2331)
- F8: done (system/35e 0389959fd7: the hand row of 35e_monster_manual_2 removed from 35e-holds.tsv; its race file
  holds only the 2 monsters its ogl.txt names as the only Open Game Content, its ability file 9 rows of their traits;
  `book_lane.hold_rules` and `private_deal` without the row: empty; run: ability 9, monster 2, check yellow)
- after the fixes: done (tool files of system/modern copied to the 10 other branches, one commit each; the trees
  `scripts`, `crates`, `docs/testing` are the same on all 11 (`git rev-parse origin/system/<S>:scripts`); status
  run per branch, changed and committed on 35e and 3e only; unit tests of the changed files 175 passed, 2 skipped
  (both pass with `book_lane_data` on PATH), Rust bin tests 2 passed, `python3 scripts/test_inventory.py check` ok;
  receipt `docs/stc/system-lanes/<S>-fix5.md` on each branch)

FIX LANE 5: DONE
