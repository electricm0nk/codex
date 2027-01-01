# E4.7 scout, run B2 (resend; read-only)
SHA read: tranche-47 = 94396f2d42939e59c7be470f4dc393ab51e4f35a; card branch origin/stc47/e4.7 = 63cb8a48a72fdbbca7db91d2de5b84fb7a0d72e8 (3 commits, merge-base cadb95e2e1 = the B1 scout SHA).
Row E4.7 = todo; E0.MC = complete (kanban at tranche-47). Dependency met.
Prior scout: /home/ubuntu/cargo-target/stc47-handoff/B1/e4.7/scout.md (all of it still holds; its 3 "moved" items stand: map path epic_4/names-map.tsv; list (a) TSV read only from a fresh census run; list (b) matched=153/55 without the sample).

## What moved since B1 (cmd: git diff --name-only cadb95e..origin/tranche-47 vs the branch's file list, comm -12)
- tranche-47 is 47 commits ahead of the branch base. Overlap with the branch's 1572 changed files: 2 (docs/testing/test-inventory.tsv, docs/testing/test-inventory.md). Union-merge the tsv, then run `test_inventory.py render` and `check`. No data/, src/, apps/ file overlaps.
- Anchors re-checked at 94396f2d42: hidden_from_market equipment_catalog.rs:744; base_item_of ir_converter.rs:826 (card said 825-829). Unchanged.
- Count of claims that moved: 0 of the card's claims; 1 mechanical (test-inventory overlap).

## Branch state (built, do not build again)
Commits: bae0084ecd rename script + template found by twin; 9f7178164e data rename (all 7 tables + corpus + settled); 63cb8a48a7 receipt, verify record; "4 hub tests wait on the hub token" (hub-tests.patch in the package: a file under the hub token this card lacks -> fold/lead).
Files outside data/: equipment_catalog.rs, tests/market_counts.rs, settle_equipment_prices.rs (outside the Q3 grant; grant the lead should confirm), equipment_resolver.rs test a_potion_and_the_darkwood_buckler_carry_their_own_names, census script + test, rename_equipment_records.py + test, golden_digests.txt, corpus-price-causes.json.

## Next steps
rebase the branch on origin/tranche-47 (branch is unpushed to tranche; never rebase tranche itself); union-merge test-inventory; rerun the acceptance (census `list (a): 0 rows`, resolver test, rules_tables_package --check, gen_settled_corpus --check); then fold and close.
RED command: the lead's, unchanged (exit 1, "list (b): 55 lines not matched of 234 ..."; on the pre-change tree). Not re-run here: scout runs no tree and no cargo.
## Open questions (D-14 defaults)
- Hub-token tests (hub-tests.patch): default = leave to the lead/fold with the hub token; name the file in `declined` if refused.
- settle_equipment_prices.rs write: default granted as same-name-test file; log as fence exit if not.
Not covered: saved characters holding old names; the 4 ids that stop answering by name (estimate).
