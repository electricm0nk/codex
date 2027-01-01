# Lane legacy_of_dragons

Book id: legacy_of_dragons. PCGen path: pathfinder/paizo/player_companion/legacy_of_dragons. Card: CODEX-287.

## Kinds (command: jq .kinds data/corpus/legacy_of_dragons/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 25 | 0 | 25 |
| class_feature | 0 | 178 | 178 |
| companion | 0 | 39 | 39 |
| feat | 0 | 17 | 17 |
| race_trait | 16 | 0 | 16 |
| spell | 0 | 13 | 13 |
| trait | 0 | 13 | 13 |

## Books it needs

- Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
- Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
- Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
- Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
- Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
- Advanced Race Guide	pathfinder/paizo/roleplaying_game/advanced_race_guide	held:advanced_race_guide
- Magical Marketplace	pathfinder/paizo/player_companion/magical_marketplace	lane:magical_marketplace
- Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
- Pathfinder Unchained	pathfinder/paizo/roleplaying_game/pathfinder_unchained	held:pathfinder_unchained

## Run

Run: 21.68 s wall, 105364 KB peak. Check exit: 0.

## Todo entries

- class_feature: 140 unit(s) not made in the lane | data/corpus/legacy_of_dragons/class_feature/ | python3 scripts/book_lane.py run --id legacy_of_dragons --pcgen-path pathfinder/paizo/player_companion/legacy_of_dragons (after the join's generators), then check
- companion: 39 unit(s) not made in the lane | data/corpus/legacy_of_dragons/companion/ | python3 scripts/book_lane.py run --id legacy_of_dragons --pcgen-path pathfinder/paizo/player_companion/legacy_of_dragons (after the join's generators), then check
- feat: 17 unit(s) not made in the lane | data/corpus/legacy_of_dragons/feat/ | python3 scripts/book_lane.py run --id legacy_of_dragons --pcgen-path pathfinder/paizo/player_companion/legacy_of_dragons (after the join's generators), then check
- spell: 7 unit(s) not made in the lane | data/corpus/legacy_of_dragons/spell/ | python3 scripts/book_lane.py run --id legacy_of_dragons --pcgen-path pathfinder/paizo/player_companion/legacy_of_dragons (after the join's generators), then check
- trait: 10 unit(s) not made in the lane | data/corpus/legacy_of_dragons/trait/ | python3 scripts/book_lane.py run --id legacy_of_dragons --pcgen-path pathfinder/paizo/player_companion/legacy_of_dragons (after the join's generators), then check
- third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/legacy_of_dragons/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/legacy_of_dragons"/*.pcc

## Scope check

Clean: only data/corpus/legacy_of_dragons/ changed before this receipt.
