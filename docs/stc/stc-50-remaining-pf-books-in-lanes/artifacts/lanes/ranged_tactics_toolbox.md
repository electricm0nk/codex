# Lane receipt: ranged_tactics_toolbox

- Book id: ranged_tactics_toolbox
- PCGen path: pathfinder/paizo/player_companion/ranged_tactics_toolbox
- Card: CODEX-302

## Kinds (jq .kinds data/corpus/ranged_tactics_toolbox/book.json)

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| class_feature | 0 | 45 | 45 |
| equipment | 0 | 61 | 61 |
| equipment_modifier | 0 | 24 | 24 |
| feat | 0 | 22 | 22 |
| spell | 0 | 6 | 6 |

## Needs (book_lane.py needs)
- Bestiary: held:bestiary
- Advanced Player's Guide: held:advanced_players_guide
- Ultimate Magic: held:ultimate_magic

## Run
- Wall 11.55 s, max memory 105072 KB
- check exit 0

## Todo entries
- class_feature, equipment, equipment_modifier, feat, spell: units not made in the lane; left to the join's generators, then rerun run and check
- third-party COPYRIGHT line [3] in the .pcc files: review the units it names before records ship (grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/player_companion/ranged_tactics_toolbox/*.pcc)

## Scope check
Clean: git status showed only data/corpus/ranged_tactics_toolbox/.
