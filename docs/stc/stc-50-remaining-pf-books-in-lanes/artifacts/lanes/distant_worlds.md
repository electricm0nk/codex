# Lane distant_worlds (CODEX-231)

Book id distant_worlds; PCGen path pathfinder/paizo/campaign_setting/distant_worlds.

| kind | held | excluded (to join) | pcgen |
|---|---|---|---|
| equipment | 0 | 3 | 3 |
| language | 2 | 0 | 2 |
| monster | 0 | 6 | 6 |
| monster_ability | 0 | 14 | 14 |
| spell | 0 | 2 | 2 |

(`jq .kinds data/corpus/distant_worlds/book.json`)

Needs: Ultimate Combat (pathfinder/paizo/roleplaying_game/ultimate_combat, held:ultimate_combat).

Run: 33.14 s, 104212 KB. Check exit: 0.

Todo entries (5):
- equipment: 3 unit(s) not made in the lane | data/corpus/distant_worlds/equipment/ | rerun after the join's generators, then check
- monster: 6 unit(s) not made in the lane | data/corpus/distant_worlds/monster/ | same
- monster_ability: 14 unit(s) not made in the lane | data/corpus/distant_worlds/monster_ability/ | same
- spell: 2 unit(s) not made in the lane | data/corpus/distant_worlds/spell/ | same
- third-party COPYRIGHT line(s) [3, 4, 5, 6] in distant_worlds/*.pcc: review the units they name before records ship

Scope check: clean (only data/corpus/distant_worlds/ changed).
