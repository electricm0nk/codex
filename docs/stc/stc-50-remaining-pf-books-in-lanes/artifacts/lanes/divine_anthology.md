# Lane receipt: divine_anthology

Book id divine_anthology; PCGen path pathfinder/paizo/player_companion/divine_anthology; card CODEX-262.

## Kinds (jq .kinds data/corpus/divine_anthology/book.json)

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 14 | 14 | 0 |
| class_feature | 121 | 0 | 121 |
| deity | 7 | 0 | 7 |
| domain | 18 | 18 | 0 |
| equipment | 5 | 0 | 5 |
| feat | 1 | 0 | 1 |
| spell | 14 | 0 | 14 |
| template | 1 | 1 | 0 |
| trait | 37 | 0 | 37 |

## Books it needs (python3 scripts/book_lane.py needs ...)

    Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
    Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
    Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
    Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
    Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
    Inner Sea Gods	pathfinder/paizo/campaign_setting/inner_sea_gods	held:inner_sea_gods
    Mythic Adventures	pathfinder/paizo/roleplaying_game/mythic_adventures	held:mythic_adventures
    Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
    Ultimate Intrigue	pathfinder/paizo/roleplaying_game/ultimate_intrigue	held:ultimate_intrigue
    Dragon Empires Gazetteer	pathfinder/paizo/campaign_setting/dragon_empires_gazetteer	lane:dragon_empires_gazetteer

## Run

Run: 25.35 s wall, 105116 KB max resident. Check exit: 0 (lane check green).

## Todo entries

- class_feature: 121 unit(s) not made in the lane | data/corpus/divine_anthology/class_feature/ | python3 scripts/book_lane.py run --id divine_anthology --pcgen-path pathfinder/paizo/player_companion/divine_anthology (after the join's generators), then check
- deity: 7 unit(s) not made in the lane | data/corpus/divine_anthology/deity/ | python3 scripts/book_lane.py run --id divine_anthology --pcgen-path pathfinder/paizo/player_companion/divine_anthology (after the join's generators), then check
- equipment: 5 unit(s) not made in the lane | data/corpus/divine_anthology/equipment/ | python3 scripts/book_lane.py run --id divine_anthology --pcgen-path pathfinder/paizo/player_companion/divine_anthology (after the join's generators), then check
- feat: 1 unit(s) not made in the lane | data/corpus/divine_anthology/feat/ | python3 scripts/book_lane.py run --id divine_anthology --pcgen-path pathfinder/paizo/player_companion/divine_anthology (after the join's generators), then check
- spell: 14 unit(s) not made in the lane | data/corpus/divine_anthology/spell/ | python3 scripts/book_lane.py run --id divine_anthology --pcgen-path pathfinder/paizo/player_companion/divine_anthology (after the join's generators), then check
- trait: 37 unit(s) not made in the lane | data/corpus/divine_anthology/trait/ | python3 scripts/book_lane.py run --id divine_anthology --pcgen-path pathfinder/paizo/player_companion/divine_anthology (after the join's generators), then check
- third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/divine_anthology/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/divine_anthology"/*.pcc

## Scope check

git status --porcelain listed only data/corpus/divine_anthology/ paths: clean.
