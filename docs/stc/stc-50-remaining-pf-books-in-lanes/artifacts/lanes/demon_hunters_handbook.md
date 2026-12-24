# Lane demon_hunters_handbook (CODEX-259)

Book id: demon_hunters_handbook. PCGen path: pathfinder/paizo/player_companion/demon_hunters_handbook.

## Kinds (command: jq .kinds data/corpus/demon_hunters_handbook/book.json)

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 8 | 8 | 0 |
| equipment | 21 | 0 | 21 (left to the join's generators) |
| feat | 7 | 0 | 7 (join) |
| spell | 6 | 0 | 6 (5 join, 1 third-party copyright: detect_demon) |
| trait | 10 | 0 | 10 (9 join, 1 third-party copyright: trait_demon_proof_mind) |

## Needs
Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide), held:advanced_players_guide.

## Run
run: 18.38 s, 104728 KB. check exit: 0.

## Todo entries
- equipment: 21 unit(s) not made in the lane (join generators, then run and check again)
- feat: 7 unit(s) not made in the lane (same)
- spell: 5 unit(s) not made in the lane (same)
- trait: 9 unit(s) not made in the lane (same)
- third-party COPYRIGHT lines [3..13] of the .pcc: review the units they name (grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/player_companion/demon_hunters_handbook/*.pcc)

## Scope check
Clean: git status --porcelain showed only data/corpus/demon_hunters_handbook/ before the receipt.
