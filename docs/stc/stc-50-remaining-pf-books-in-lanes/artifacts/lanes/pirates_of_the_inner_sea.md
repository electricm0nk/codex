# Lane receipt: pirates_of_the_inner_sea (CODEX-299)

- Book id: pirates_of_the_inner_sea
- PCGen path: pathfinder/paizo/player_companion/pirates_of_the_inner_sea
- Card: CODEX-299

## Kinds (command: `jq .kinds data/corpus/pirates_of_the_inner_sea/book.json`)

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| class | 0 | 1 | 1 |
| class_feature | 0 | 40 | 40 |
| equipment | 0 | 34 | 34 |
| spell | 0 | 6 | 6 |
| trait | 0 | 26 | 26 |

All kinds are left to the batch join's whole-tree generators.

## Needs
Advanced Player's Guide | pathfinder/paizo/roleplaying_game/advanced_players_guide | held:advanced_players_guide

## Run
11.12 s, 104720 KB. Check exit: 0 (lane check green).

## Todo entries (6)
- class: 1 unit(s) not made in the lane
- class_feature: 40 unit(s) not made in the lane
- equipment: 34 unit(s) not made in the lane
- spell: 6 unit(s) not made in the lane
- trait: 26 unit(s) not made in the lane
- third-party COPYRIGHT line [3] to review before records ship: `grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/player_companion/pirates_of_the_inner_sea/*.pcc`

## Scope check
Clean: only data/corpus/pirates_of_the_inner_sea/ changed before the receipt.
