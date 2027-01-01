# Lane receipt: cities_of_golarion

Book id cities_of_golarion; PCGen path pathfinder/paizo/campaign_setting/cities_of_golarion; card CODEX-227.

Kinds (command: `jq .kinds data/corpus/cities_of_golarion/book.json`)

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| equipment | 0 | 1 | 1 |
| feat | 0 | 7 | 7 |
| spell | 0 | 1 | 1 |

Needs: Bestiary (pathfinder/paizo/roleplaying_game/bestiary, held:bestiary).

Run: 16.49 s, 103812 KB. Check exit: 0.

Todo entries:
- equipment: 1 unit(s) not made in the lane (join generators, then rerun and check)
- feat: 7 unit(s) not made in the lane (same)
- spell: 1 unit(s) not made in the lane (same)
- third-party COPYRIGHT line [3]: review the units it names before records ship (`grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/cities_of_golarion"/*.pcc`)

Scope check: clean (only data/corpus/cities_of_golarion/ and this receipt).
