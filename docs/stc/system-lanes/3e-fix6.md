# Fix lane 6: 3e

Parked branch `system/3e` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix6-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 64 (`git ls-tree --name-only origin/system/3e data/corpus/ | grep -c '/3e_'`).
- Held: 16; records: 18381 (`grep '^Totals' docs/stc/system-lanes/3e-status.md`, made by
  `python3 scripts/system_lane_status.py 3e` with `book_lane_data` on PATH).
- Of the held, for a private repo: 9 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/3e-private-repo.tsv | wc -l`).

## What changed

- G1: 3e_codexarcanis, the template of codexarcanis_templates.lst line 74: the plural of a flagged name in its SAB token hidden.
- G2: LICENSE.json of the 64 books written again (only that file): product_identity_source names the row flags; section_15 holds the .pcc COPYRIGHT lines and then the Section 15 entries of the book folder's OGL text file the .pcc lacks (40 books gain lines).
- G3 a: the 35e race rule: monster_generic -> race_generic 43 (3e_srdmonsters 19, 3e_mythicraces 18, 3e_faeries 5, 3e_srdpsionics 1); race_generic -> monster_generic 2 (3e_guardian, 3e_slayerscent: MONSTERCLASS and FAVCLASS, as the 35e row); 3e_starfarershb 1 .MOD monster_mod -> race_mod. G3 d: ability_mod -> feat_mod 3e_against_the_shadow 11, 3e_stone 8, 3e_sorcerysteam 1.

The tool files (`scripts/`, `crates/`, `docs/testing/`) are those of `system/modern` after G1-G3, one commit
(`git rev-parse origin/system/<S>:scripts` is the same on all 11 branches). Unit tests of the changed files:
`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py scripts/tests/test_book_lane.py
scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
scripts/tests/test_system_lane_no_protected_names.py scripts/tests/test_pi_scrub.py -q` (with `book_lane_data` on
PATH): 185 passed; `python3 scripts/test_inventory.py check`: ok. No Rust file changed.

## Limits

- G1: a plural is `s` or `es` after a flagged name of 3 letters or more; an irregular plural (`-ves`, `-ies` from
  `-y`) is not matched.
- G2: Section 15 entries of a text file wrapped with no closing mark between them are carried as one element (the
  text is whole, the split coarser).

## Still open

Nothing for this branch.
