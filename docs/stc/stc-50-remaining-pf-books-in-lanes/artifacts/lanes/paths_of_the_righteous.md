# Lane receipt: paths_of_the_righteous (CODEX-296)

- Book id: paths_of_the_righteous
- PCGen path: pathfinder/paizo/player_companion/paths_of_the_righteous
- Card: CODEX-296
- Run: 21.36 s, 105220 KB (`/usr/bin/time` around `book_lane.py run`)
- Check exit: 0 ("lane check green")
- Scope check: clean (only data/corpus/paths_of_the_righteous/ changed)

## Kinds (command: `jq .kinds data/corpus/paths_of_the_righteous/book.json`)

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| class | 0 | 14 | 14 |
| class_feature | 0 | 178 | 178 |
| equipment | 0 | 1 | 1 |
| feat | 0 | 13 | 13 |
| language | 1 | 0 | 1 |
| skill | 4 | 0 | 4 |
| spell | 0 | 3 | 3 |
| template | 3 | 0 | 3 |

## Books it needs
Held: advanced_players_guide, ultimate_magic, ultimate_combat, advanced_class_guide, inner_sea_gods, inner_sea_world_guide, inner_sea_magic, occult_adventures, ultimate_intrigue, horror_adventures.
Lanes: chronicle_of_the_righteous, magic_tactics_toolbox.

## Todo entries
- class: 14 unit(s) not made in the lane (join generators, then rerun run and check)
- class_feature: 178 unit(s) not made in the lane (same)
- equipment: 1 unit(s) not made in the lane (same)
- feat: 13 unit(s) not made in the lane (same)
- spell: 3 unit(s) not made in the lane (same)
- third-party COPYRIGHT line [3]: review units it names before records ship (`grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/player_companion/paths_of_the_righteous/*.pcc`)
