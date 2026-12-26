# Fix lane 6: 35e

Parked branch `system/35e` (no pull request, no merge). Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1
--oneline`). Progress of the lane: `docs/stc/system-lanes/fix6-progress.md` on `system/modern`. No name that PCGen
flags is written here.

## Counts

- Books on the branch: 75 (`git ls-tree --name-only origin/system/35e data/corpus/ | grep -c '/35e_'`).
- Held: 61; records: 25932 (`grep '^Totals' docs/stc/system-lanes/35e-status.md`, made by
  `python3 scripts/system_lane_status.py 35e` with `book_lane_data` on PATH).
- Of the held, for a private repo: 50 (`awk -F'\t' 'NR>3' docs/stc/system-lanes/35e-private-repo.tsv | wc -l`).

## What changed

- G2: LICENSE.json of the 75 books written again (only that file): product_identity_source names the row flags; section_15 holds the .pcc COPYRIGHT lines and then the Section 15 entries of the book folder's OGL text file the .pcc lacks (22 books gain lines). 35e_monster_manual_2 gains the SRD line of its ogl.txt.
- G3 c: 35e_nuisances, its race file line 12, race_generic -> monster_generic; the 7 half-dragon rows of 35e_book_2_outcastia_players_guide stay races (LEVELADJUSTMENT); 35e-fix5.md corrected. G3 d: ability_mod -> feat_mod 35e_quintranger 8, 35e_shadows_of_shinobi 3. G3 e: exact twin .MOD rows named in rows.not_units, not written twice: 35e_book_2_outcastia_players_guide 18, 35e_rsrd_epic 12, 35e_slayersamazons 1, 35e_quintranger 1 (records 25964 -> 25932).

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
