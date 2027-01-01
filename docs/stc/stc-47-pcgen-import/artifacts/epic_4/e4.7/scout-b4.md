# E4.7 scout, run B4 (read-only)
SHA read: tranche-47 = 7d9fcf84f50e8dd92f5a7449d81238b3606bc7f8; card branch origin/stc47/e4.7 = 6a97b497335b97ab3d816948f5c944ceca5a5111. Wrong-base check: BASEOK. Row E4.7 = todo (tokens data,hub,diff fold); E0.MC = complete. Dependency met.
Prior scouts (B1-B3) hold: /home/ubuntu/cargo-target/stc47-handoff/B3/e4.7/scout.md, B2/e4.7/scout.md.

## What still holds
- D-34 (decisions.md:128): E4.7 holds hub + character_hub.rs; apply artifacts/epic_4/e4.7/hub-tests.patch (4 hunks at ~20194, 23543, 23585, 25191); 2 of the 4 tests are slow-tier (--include-ignored).
- Anchor: hidden_from_market at equipment_catalog.rs:744 on tranche-47.
- Branch already merged tranche-47 at 94396f2d42; the merge-base with tranche-47 is f875878fd8; tranche-47 is 37 commits past the branch.

## What moved (claims moved: 1)
- Overlap between the branch's changes and tranche-47 grew. cmd: comm -12 of `git diff --name-only 94396f2d42 origin/tranche-47` and `git diff --name-only origin/tranche-47...origin/stc47/e4.7` gives 3 files:
  docs/testing/test-inventory.tsv, docs/testing/test-inventory.md (union-merge tsv, then `test_inventory.py render` + `check`), and
  src/rules_core/rules_catalog/golden_digests.txt (new: spell-list commits 16cee551fa and 4982169654 changed 14 digest lines; the branch changed 20). Likely different lines, so it may merge clean; if it conflicts, take tranche-47's version and regenerate the digests from the merged tree (never hand-edit), then re-run the golden digest test.
- No data/ or src/ file other than those overlaps.

## Files
Branch files outside data/: equipment_catalog.rs, tests/market_counts.rs, settle_equipment_prices.rs (outside the Q3 grant; default granted, log as fence exit), equipment_resolver.rs, census script + test, rename_equipment_records.py + test, golden_digests.txt, corpus-price-causes.json, names-map.tsv, receipt. Plus character_hub.rs via patch.

## Locks
lane-names, hub, data, build slot; merge for fold/close.

## Steps
1 take locks; merge origin/tranche-47 (no rebase, no force-push); resolve the 3 overlaps as above.
2 git apply --check then apply hub-tests.patch; commit.
3 run the 4 hub tests via the door in apps/desktop/src-tauri (2 with --include-ignored); quote N passed.
4 re-run acceptance: census `list (a): 0 rows`; resolver test; rules_tables_package --check; gen_settled_corpus --check.
5 one verify, name gate, inventory render+check, receipt, fold, close.

## RED (lead's; not re-run, scout runs no tree)
exit 1, "list (b): 55 lines not matched of 234 EQUIPNAME lines ..." on the pre-change tree.

## Open questions (D-14)
- settle_equipment_prices.rs outside Q3 grant: default granted; log as fence exit.
Not covered: saved characters holding old names; 4 ids that stop answering by name (estimate).
