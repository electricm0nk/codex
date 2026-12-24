# Lane receipt: heroes_of_the_wild

Book id heroes_of_the_wild; PCGen path pathfinder/paizo/player_companion/heroes_of_the_wild; card CODEX-282.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| class_feature | 0 | 77 | 77 |
| equipment | 0 | 32 | 32 |
| feat | 0 | 21 | 21 |
| race_trait | 8 | 0 | 8 |
| spell | 0 | 17 | 17 |
| trait | 0 | 12 | 12 |

Kinds counts: jq .kinds data/corpus/heroes_of_the_wild/book.json

## Needs
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment

## Run
Wall 20.79 s, max memory 104788 KB. Check exit 0 (lane check green).

## Todo entries
- class_feature: 77 unit(s) not made in the lane | data/corpus/heroes_of_the_wild/class_feature/
- equipment: 32 unit(s) not made in the lane | data/corpus/heroes_of_the_wild/equipment/
- feat: 21 unit(s) not made in the lane | data/corpus/heroes_of_the_wild/feat/
- spell: 17 unit(s) not made in the lane | data/corpus/heroes_of_the_wild/spell/
- trait: 12 unit(s) not made in the lane | data/corpus/heroes_of_the_wild/trait/
- third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/heroes_of_the_wild/*.pcc

## Scope check
Clean: only data/corpus/heroes_of_the_wild/ changed (git status --porcelain).
