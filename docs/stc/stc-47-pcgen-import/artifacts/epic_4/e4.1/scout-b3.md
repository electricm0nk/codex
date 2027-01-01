# Scout E4.1 (Run B3), read-only
SHA read: 1a90ff96c820448b8a58d15c7585cb6cac31c243 (origin/tranche-47). Card branch origin/stc47/e4.1 @ b51a051c5c (8 commits ahead; merge-base cadb95e2e1; 50 commits behind tranche-47). Base b7de7a56a5 is an ancestor of origin/tranche-47: OK.
Kanban at that SHA: E0.MC complete; E4.1 todo, tokens `data,diff (fold)` (D-33), deps met.
Lead note and D-33 read. Earlier scouts (B1, B2) in the branch: artifacts/epic_4/e4.1/scout.md, scout-b2.md.

## What still holds
- RED reproduced on tranche-47 data: BARD_SPELL_LIST.json has 264 rows, Allegro / Tap Inner Beauty absent -> `264 []`, exit 1. Matches the lead's RED.
- Cited anchors at tranche-47: class_bard_skald.rs:1980 (fn), :1996 (bard_spell_level); class_spell_levels.rs:59/76 use casts_from_the_sorcerer_and_cleric_lists.
- No file changed on both sides since the merge-base except docs/testing/test-inventory.md and .tsv (union merge, then `python3 scripts/test_inventory.py render` and `check`). No data, src, golden_digests, pi-sweep overlap. Command: git diff --name-only $MB origin/tranche-47 | grep -Fxf <(git diff --name-only $MB origin/stc47/e4.1)

## What moved (claims moved: 1)
1. Difference lists are not at docs/stc/.../differences-sheet.tsv (that path does not exist at either ref). They are tests/fixtures/pcg_characters/differences-sheet.tsv, differences-import.tsv, difference-count.txt (these three changed on tranche-47 since the merge-base). `classlist.` rows: sheet = 96 on tranche-47 AND 96 on the card branch (the branch has not touched the list: fold not yet run); import = 0. Command: git show <ref>:tests/fixtures/pcg_characters/differences-sheet.tsv | awk '/classlist\./{n++} END{print n}'. The close step's 96 matches; the receipt's 94 differs by 2 (the 2 are for the fold/fix stage to attribute: rows of classes outside the card's lists, e.g. pf_Cleric 2 and pf_Paladin 6 are character-keyed, per-class counts: antipaladin 14, magus 15, druid 44, drizzt_dourden 15, pf_Paladin 6, pf_Cleric 2).

## Plan for the remaining stages
merge origin/tranche-47 into stc47/e4.1 (merge commit, no force-push; union-merge the inventory), run the acceptance (census --out, population awk = 0, --check, six-spell test), one verify, then fold (rewrite the three lists, expect 0 `classlist.` rows of this card left), name gate on `git diff origin/develop...HEAD`, close.

## File list
Unchanged from B1 scout: data/rules_tables/{crb,apg,acg}/*_spell_list, class_spell_levels.rs, rules_data_package.rs, schema, control_tests.rs, the pilot_compute class files, golden_digests.txt, census script and test, test-inventory. Fold adds: tests/fixtures/pcg_characters/differences-sheet.tsv, difference-count.txt.

## RED command
The lead's command, exit 1, `264 []`.

## Open questions (D-14 defaults)
None new. Q1-Q5 as in B1 (base=yes only; bare-table rules call class_spell_level; NPC/prestige/monster lists in card; census drops psionic discipline list; Oracle second special case removed).

## Does not cover
No cargo or census run (read-only). The 96 vs 94 gap is not attributed; it needs the fold's own output.
