# Fix lane 5: 35e

Parked branch `system/35e` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix5-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 75 (`git ls-tree --name-only origin/system/35e data/corpus/ | grep -c '/35e_'`).
- Held: 61; records: 25964 (`grep '^Totals' docs/stc/system-lanes/35e-status.md`, made by
  `python3 scripts/system_lane_status.py 35e`).
- Of the held, for a private repo: 50 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/35e-private-repo.tsv | wc -l`).

## What changed

F3: 35e_practical_enchanter, one ABILITY token keeps its text. F5: LICENSE.json of the 74 books then on the branch. F6 a: 119 RACE records with MONSTERCLASS filed as monster, 25 with CR and no MONSTERCLASS as race (corrected by fix lane 6 G3 c: 17 of them carry FAVCLASS, 8 do not: the 7 half-dragon rows of the race file of 35e_book_2_outcastia_players_guide, lines 19 to 25, carry LEVELADJUSTMENT, player options, and stay races; the row of the race file of 35e_nuisances, line 12, a Fine creature with CR and no LEVELADJUSTMENT, is a monster and is back in monster_generic), 15 .MOD records race_mod -> monster_mod; F6 b: 62 feats-file rows filed as ability (35e_nuisances 60, 35e_ogc_psicrystal_hitdice 2); F6 d: 11 exact twins in 35e_rsrd_basics dropped and named. F7: the receipt's open question corrected. F8: 35e_monster_manual_2 off the hand list and run (ability 9, monster 2). The private-repo list names the permission files of 35e_masterworkqualities and 35e_neiyar (F1 b).

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after F1-F7, one commit
(`git rev-parse origin/system/35e:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q`: 175 passed, 2 skipped (the 2
pass with `book_lane_data` on PATH); `cargo test --locked -p codex-ingest --bin book_lane_data`: 2 passed.

## Still open

Operator: the books held only as pi_review for a flagged name that is also a rules word (35e_dragons, 35e_evil, 35e_questionloyalty, 35e_midnight35; command in rerun.md on system/modern). The centaur row of 35e_slayerscent (MONSTERCLASS and FAVCLASS) is a monster by the monsterclass rule; fix lane 6 G3 a gives 3e the same rule, so the 3e row is a monster too.
