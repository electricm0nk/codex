# Lane curse_of_the_crimson_throne_ap12

Book id: curse_of_the_crimson_throne_ap12. PCGen path: pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap12. Card: CODEX-315.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| equipment | 0 | 8 | 8 |
| monster | 0 | 1 | 1 |
| monster_ability | 0 | 4 | 4 |

(command: jq .kinds data/corpus/curse_of_the_crimson_throne_ap12/book.json)

Books needed: 0 (output of: python3 scripts/book_lane.py needs ...: "0 need(s); 4 todo entr(ies)").

Run: 10.68 s wall, 104824 KB. Check exit: 0 ("lane check green").

Todo entries:
- equipment: 8 unit(s) not made in the lane (join generators, then rerun and check)
- monster: 1 unit(s) not made in the lane (same)
- monster_ability: 4 unit(s) not made in the lane (same)
- third-party COPYRIGHT line(s) [3, 4, 5]: review the units they name before records ship (grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap12/*.pcc)

Scope check: clean (only data/corpus/curse_of_the_crimson_throne_ap12/ changed before the receipt).
