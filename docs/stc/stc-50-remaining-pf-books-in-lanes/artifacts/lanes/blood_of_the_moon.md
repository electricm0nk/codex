# Lane receipt: blood_of_the_moon

Book id blood_of_the_moon; PCGen path pathfinder/paizo/player_companion/blood_of_the_moon; card CODEX-252.

Kinds (command: `jq .kinds data/corpus/blood_of_the_moon/book.json`):

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 77 | 77 | 0 |
| class_feature | 36 | 0 | 36 (join) |
| equipment | 21 | 0 | 21 (join) |
| feat | 16 | 0 | 16 (join) |
| race_trait | 1 | 1 | 0 |
| spell | 3 | 0 | 3 (join) |
| trait | 19 | 0 | 19 (join) |

Needs: advanced_players_guide, ultimate_combat, ultimate_magic (all held).

Run: 23.13 s, 104832 KB. Check exit: 0.

Todo entries (6):
- class_feature: 36 units not made in the lane (join generators, then rerun run and check)
- equipment: 21 units, same
- feat: 16 units, same
- spell: 3 units, same
- trait: 19 units, same
- third-party COPYRIGHT line [3] in the .pcc files: review the units it names before records ship

Scope check: clean (only data/corpus/blood_of_the_moon/ changed).
