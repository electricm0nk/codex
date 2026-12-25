# Lane receipt: heroes_of_the_high_court

Book id heroes_of_the_high_court, PCGen path pathfinder/paizo/player_companion/heroes_of_the_high_court, card CODEX-280.

## Kinds (jq .kinds data/corpus/heroes_of_the_high_court/book.json)

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 22 | 22 | 0 |
| class_feature | 143 | 0 | 143 |
| deity | 1 | 0 | 1 |
| domain | 2 | 2 | 0 |
| equipment | 19 | 0 | 19 |
| feat | 22 | 0 | 22 |
| race_trait | 7 | 7 | 0 |
| spell | 10 | 0 | 10 |
| template | 1 | 1 | 0 |
| trait | 7 | 0 | 7 |

## Books it needs

```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Inner Sea World Guide	pathfinder/paizo/campaign_setting/inner_sea_world_guide	held:inner_sea_world_guide
Ultimate Intrigue	pathfinder/paizo/roleplaying_game/ultimate_intrigue	held:ultimate_intrigue
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
Pathfinder Unchained	pathfinder/paizo/roleplaying_game/pathfinder_unchained	held:pathfinder_unchained
Dragon Empires Gazetteer	pathfinder/paizo/campaign_setting/dragon_empires_gazetteer	lane:dragon_empires_gazetteer
```

Run: 23.20 s, 105540 KB. Check exit: 0.

## Todo entries

```
class_feature: 143 unit(s) not made in the lane | data/corpus/heroes_of_the_high_court/class_feature/ | python3 scripts/book_lane.py run --id heroes_of_the_high_court --pcgen-path pathfinder/paizo/player_companion/heroes_of_the_high_court (after the join's generators), then check
deity: 1 unit(s) not made in the lane | data/corpus/heroes_of_the_high_court/deity/ | python3 scripts/book_lane.py run --id heroes_of_the_high_court --pcgen-path pathfinder/paizo/player_companion/heroes_of_the_high_court (after the join's generators), then check
equipment: 19 unit(s) not made in the lane | data/corpus/heroes_of_the_high_court/equipment/ | python3 scripts/book_lane.py run --id heroes_of_the_high_court --pcgen-path pathfinder/paizo/player_companion/heroes_of_the_high_court (after the join's generators), then check
feat: 22 unit(s) not made in the lane | data/corpus/heroes_of_the_high_court/feat/ | python3 scripts/book_lane.py run --id heroes_of_the_high_court --pcgen-path pathfinder/paizo/player_companion/heroes_of_the_high_court (after the join's generators), then check
spell: 10 unit(s) not made in the lane | data/corpus/heroes_of_the_high_court/spell/ | python3 scripts/book_lane.py run --id heroes_of_the_high_court --pcgen-path pathfinder/paizo/player_companion/heroes_of_the_high_court (after the join's generators), then check
trait: 7 unit(s) not made in the lane | data/corpus/heroes_of_the_high_court/trait/ | python3 scripts/book_lane.py run --id heroes_of_the_high_court --pcgen-path pathfinder/paizo/player_companion/heroes_of_the_high_court (after the join's generators), then check
```

Scope check: only data/corpus/heroes_of_the_high_court/ changed (clean).
