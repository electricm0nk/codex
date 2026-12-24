# Lane receipt: undead_slayers_handbook

Book id undead_slayers_handbook; PCGen path pathfinder/paizo/player_companion/undead_slayers_handbook; card CODEX-306.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 6 | 0 | 6 |
| class | 0 | 2 | 2 |
| class_feature | 0 | 54 | 54 |
| equipment | 0 | 26 | 26 |
| feat | 0 | 7 | 7 |
| spell | 0 | 8 | 8 |
| trait | 0 | 8 | 8 |

(command: `jq .kinds data/corpus/undead_slayers_handbook/book.json`)

Needs: Bestiary, Advanced Player's Guide, Ultimate Magic, Ultimate Combat, Ultimate Equipment.

Run: 21.96 s, 105112 KB. Check exit: 0.

Todo entries (7):
- class, class_feature, equipment, feat, spell, trait: units not made in the lane; made by the join's generators, then re-run `book_lane.py run` and `check`.
- third-party COPYRIGHT line [3]: review the units it names (`grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/undead_slayers_handbook"/*.pcc`).

Scope check: clean (only data/corpus/undead_slayers_handbook/ changed besides this receipt).
