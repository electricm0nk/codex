# Lane receipt: guide_to_the_river_kingdoms

Book id guide_to_the_river_kingdoms; PCGen path pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms; card CODEX-235.

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 23 | 23 | 0 |
| deity | 2 | 2 | 0 |
| equipment | 6 | 0 | 6 (join generators) |
| feat | 1 | 0 | 1 (join generators) |
| spell | 1 | 0 | 1 (join generators) |
| template | 22 | 22 | 0 |

(derive: `jq .kinds data/corpus/guide_to_the_river_kingdoms/book.json`)

Books needed: 0 (`python3 scripts/book_lane.py needs "pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms"`).
Run: 34.98 s, 104584 KB. Check exit: 0.

Todo entries (4):
- equipment: 6 unit(s) not made in the lane | data/corpus/guide_to_the_river_kingdoms/equipment/ | rerun lane run after the join's generators, then check
- feat: 1 unit(s) not made in the lane | data/corpus/guide_to_the_river_kingdoms/feat/ | same
- spell: 1 unit(s) not made in the lane | data/corpus/guide_to_the_river_kingdoms/spell/ | same
- third-party COPYRIGHT line(s) [4, 5]: review the units they name before records ship | pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms"/*.pcc

Scope check: clean (only data/corpus/guide_to_the_river_kingdoms/ changed).
