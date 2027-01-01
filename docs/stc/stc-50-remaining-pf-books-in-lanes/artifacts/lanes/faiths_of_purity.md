# Lane faiths_of_purity (CODEX-272)

Book id faiths_of_purity; PCGen path pathfinder/paizo/player_companion/faiths_of_purity.

Kinds (command: `jq .kinds data/corpus/faiths_of_purity/book.json`)

| kind | pcgen | held | excluded (left to the join) |
|---|---|---|---|
| deity | 9 | 9 | 0 |
| feat | 12 | 0 | 12 |
| spell | 8 | 0 | 8 |
| trait | 22 | 0 | 22 |

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide), held:advanced_players_guide.

Run: 20.49 s, 104916 KB. Check exit: 0.

Todo entries:
- feat: 12 unit(s) not made in the lane | data/corpus/faiths_of_purity/feat/ | rerun lane after the join's generators, then check
- spell: 8 unit(s) not made in the lane | data/corpus/faiths_of_purity/spell/ | same
- trait: 22 unit(s) not made in the lane | data/corpus/faiths_of_purity/trait/ | same
- third-party COPYRIGHT line [3] to review | pathfinder/paizo/player_companion/faiths_of_purity/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/player_companion/faiths_of_purity/*.pcc

Scope check: clean (only data/corpus/faiths_of_purity/ changed besides this receipt).
