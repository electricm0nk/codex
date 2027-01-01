# Lane receipt: rival_guide (CODEX-238)

Book id rival_guide; PCGen path pathfinder/paizo/campaign_setting/rival_guide. Kinds: `jq .kinds data/corpus/rival_guide/book.json`.

| kind | held | excluded | pcgen |
|---|---|---|---|
| equipment | 0 | 26 | 26 |
| feat | 0 | 8 | 8 |
| monster_ability | 0 | 8 | 8 |
| race_trait | 2 | 0 | 2 |
| spell | 0 | 8 | 8 |
| template | 3 | 0 | 3 |

Excluded = left to the join (whole-tree generators, workflow-instruction 4.1).

Needs: advanced_players_guide (held), bestiary (held).

Run: 29.78 s, 104696 KB. Check exit: 0 ("lane check green").

Todo entries (4):
- equipment: 26 unit(s) not made in the lane | data/corpus/rival_guide/equipment/ | run again after the join's generators, then check
- feat: 8 unit(s) not made in the lane | data/corpus/rival_guide/feat/ | same
- monster_ability: 8 unit(s) not made in the lane | data/corpus/rival_guide/monster_ability/ | same
- spell: 8 unit(s) not made in the lane | data/corpus/rival_guide/spell/ | same

Scope check: clean (only data/corpus/rival_guide/ changed besides this receipt).
