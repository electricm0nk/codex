# Scout E4.13n3 (B2, read-only). SHA read: 94396f2d42939e59c7be470f4dc393ab51e4f35a (origin/tranche-47); card branch origin/stc47/e4.13n3 = 62b14a9ffa

## Finding: the card is already built AND folded on tranche-47
- tranche-47 holds this card's commits as rebased copies: deeccb03d7 (RED), 63a1b6aea9 (fix), 89905c8234 (receipt), 4d708240e7 (retro), 7ada95960a (fold: 2 rows out, count 10394 -> 10392), bcf74d363d (fold receipt).
- VERIFIED: character_custom.rs is byte-identical on branch and tranche-47 (empty diff), so f9e8104487 content is on tranche-47.
  `git log --oneline origin/tranche-47 --grep E4.13n3`; `git range-diff 9e591b176d..62b14a9ffa deeccb03d7^..63a1b6aea9` shows commits 1-2 identical ("="); the branch's f9e8104487 (print-test reader) has no counterpart by patch id, so check its content is in 63a1b6aea9 or add it (`git diff origin/stc47/e4.13n3 origin/tranche-47 -- apps/desktop/src-tauri/src/character_custom.rs` is the check).
- Why the lead's RED chain "exits 0": `merge-base --is-ancestor origin/stc47/e4.13n3 origin/tranche-47` still exits 1 here (the branch SHAs are the pre-rebase ones; `git cherry origin/tranche-47 origin/stc47/e4.13n3` lists all 5 as "+"). The population-row half is 0: difference-table.tsv has 0 rows of custom-name-cut-at-120-characters (`awk -F'\t' '$5=="custom-name-cut-at-120-characters"' | wc -l` = 0 at origin/tranche-47); the fold removed them. So the old RED moved because B1's fold already merged, not because rows were renamed.
- Kanban row at origin/tranche-47 still `todo`, last column `—`: the close stage (row Status + last column) has not run.
- difference-count.txt at origin/tranche-47 = 10392 (`git show origin/tranche-47:tests/fixtures/pcg_characters/difference-count.txt`); recompute at the merge head.
- MAX_NAME is 400 in map.rs:179, character_custom.rs:48, customModel.ts:148 (the card text named only map.rs; the build moved all four places, D-14 default).
- 1 other row `gear.10_alarm...` is still in differences-import.tsv; its mechanism is not custom-name-cut (table has 0 of it): another card's row.

## Claims moved vs the B1 scout (84ab183f8a): 5 (difference-count 10993 -> 10392; MAX_NAME 120 -> 400 in 3 files; population 2 -> 0; kanban/branch state; RED chain meaning)

## File list: none new. Remaining work: verify branch-only f9e8104487 content is on tranche-47, close (kanban row Status + last column, receipt SHA), no rebuild.
## RED: the lead's chain is obsolete (population half 0). Card RED `cargo test -p codex-ingest --lib custom_record_keeps_a_150_character_name_whole` passed at the fold.
## Open questions (D-14 default): none.
