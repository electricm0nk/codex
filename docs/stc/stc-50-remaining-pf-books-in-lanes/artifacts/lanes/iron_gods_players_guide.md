# Lane iron_gods_players_guide (CODEX-322)

- Book id: iron_gods_players_guide
- PCGen path: pathfinder/paizo/adventure_path/iron_gods/players_guide
- Card: CODEX-322

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 0 | 4 | 4 |
| feat | 0 | 1 | 1 |
| language | 0 | 1 | 1 |
| skill | 0 | 1 | 1 |
| trait | 0 | 6 | 6 |

Derive: `jq .kinds data/corpus/iron_gods_players_guide/book.json`

- Books needed: 0 (needs output: 0 need(s); 5 todo entries)
- Run: 12.92 s, 104920 KB
- Check exit: 0 (lane check green)
- Scope check: clean (only data/corpus/iron_gods_players_guide/ changed)

## Todo entries (all: made by the whole-tree generators at the batch join)
- ability: 4 unit(s) not made in the lane | data/corpus/iron_gods_players_guide/ability/
- feat: 1 unit(s) | .../feat/
- language: 1 unit(s) | .../language/
- skill: 1 unit(s) | .../skill/
- trait: 6 unit(s) | .../trait/
Command for each: python3 scripts/book_lane.py run --id iron_gods_players_guide --pcgen-path pathfinder/paizo/adventure_path/iron_gods/players_guide (after the join's generators), then check
