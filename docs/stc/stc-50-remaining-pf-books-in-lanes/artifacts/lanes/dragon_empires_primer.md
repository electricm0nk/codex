# Lane receipt: dragon_empires_primer

Book id dragon_empires_primer; PCGen path pathfinder/paizo/player_companion/dragon_empires_primer; card CODEX-263.

| kind | held | pcgen | excluded (left to join) |
|---|---|---|---|
| ability | 36 | 36 | 0 |
| class_feature | 0 | 50 | 50 |
| domain | 1 | 1 | 0 |
| feat | 0 | 14 | 14 |
| language | 14 | 14 | 0 |
| race_trait | 5 | 5 | 0 |
| spell | 0 | 1 | 1 |
| template | 37 | 37 | 0 |
| trait | 0 | 56 | 56 |

Kinds table command: jq .kinds data/corpus/dragon_empires_primer/book.json

## Books needed
- Advanced Player's Guide (held)
- Ultimate Combat (held)
- Ultimate Magic (held)
- Advanced Class Guide (held)

## Run
Wall 21.80 s, max memory 105256 KB. Check exit 0 (lane check green).

## Todo entries (5)
- class_feature: 50 unit(s) not made in the lane | data/corpus/dragon_empires_primer/class_feature/ | python3 scripts/book_lane.py run --id dragon_empires_primer --pcgen-path pathfinder/paizo/player_companion/dragon_empires_primer (after the join's generators), then check
- feat: 14 unit(s) not made in the lane | data/corpus/dragon_empires_primer/feat/ | python3 scripts/book_lane.py run --id dragon_empires_primer --pcgen-path pathfinder/paizo/player_companion/dragon_empires_primer (after the join's generators), then check
- spell: 1 unit(s) not made in the lane | data/corpus/dragon_empires_primer/spell/ | python3 scripts/book_lane.py run --id dragon_empires_primer --pcgen-path pathfinder/paizo/player_companion/dragon_empires_primer (after the join's generators), then check
- trait: 56 unit(s) not made in the lane | data/corpus/dragon_empires_primer/trait/ | python3 scripts/book_lane.py run --id dragon_empires_primer --pcgen-path pathfinder/paizo/player_companion/dragon_empires_primer (after the join's generators), then check
- third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/dragon_empires_primer/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/dragon_empires_primer"/*.pcc

## Scope check
Clean: git status showed only data/corpus/dragon_empires_primer/.
