# Lane receipt: heroes_of_the_street

Book id heroes_of_the_street. PCGen path pathfinder/paizo/player_companion/heroes_of_the_street. Card CODEX-281.

Kinds (command: `jq .kinds data/corpus/heroes_of_the_street/book.json`):

| kind | pcgen | held | excluded (left to the join) |
|---|---|---|---|
| ability | 9 | 9 | 0 |
| class_feature | 105 | 0 | 105 |
| deity | 12 | 0 | 12 |
| domain | 13 | 13 | 0 |
| equipment | 25 | 0 | 25 |
| feat | 10 | 0 | 10 |
| race_trait | 7 | 7 | 0 |
| spell | 13 | 0 | 13 |
| trait | 15 | 0 | 15 |

Needs (7): bestiary, advanced_players_guide, ultimate_magic, ultimate_combat, advanced_class_guide (held); dragon_empires_gazetteer (lane); inner_sea_gods (held).

Run: 21.10 s, 105024 KB. Check exit: 0.

Todo entries (7):
- class_feature: 105 units not made in the lane | data/corpus/heroes_of_the_street/class_feature/ | rerun lane after the join's generators, then check
- deity: 12 units, same
- equipment: 25 units, same
- feat: 10 units, same
- spell: 13 units, same
- trait: 15 units, same
- third-party COPYRIGHT lines [3, 4, 5] to review before records ship | `grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/player_companion/heroes_of_the_street/*.pcc`

Scope check: clean (only data/corpus/heroes_of_the_street/ changed besides this receipt).
