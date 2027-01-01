# Lane receipt: ironfang_invasion_ap117

Book id ironfang_invasion_ap117; PCGen path pathfinder/paizo/adventure_path/ironfang_invasion/ap117; card CODEX-350.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 0 | 15 | 15 |
| equipment | 0 | 1 | 1 |
| spell | 0 | 7 | 7 |

Books it needs:
- Ironfang Invasion Player's Guide (lane:ironfang_invasion_players_guide)
- Ultimate Combat (held:ultimate_combat)
- Weapon Master's Handbook (lane:weapon_masters_handbook)
- Inner Sea Gods (held:inner_sea_gods)

Run: 14.18 s, 104776 KB. Check exit: 0. Scope check: clean.

Todo entries:
- ability: 15 unit(s) not made in the lane | data/corpus/ironfang_invasion_ap117/ability/ | python3 scripts/book_lane.py run --id ironfang_invasion_ap117 --pcgen-path pathfinder/paizo/adventure_path/ironfang_invasion/ap117 (after the join's generators), then check
- equipment: 1 unit(s) not made in the lane | data/corpus/ironfang_invasion_ap117/equipment/ | python3 scripts/book_lane.py run --id ironfang_invasion_ap117 --pcgen-path pathfinder/paizo/adventure_path/ironfang_invasion/ap117 (after the join's generators), then check
- spell: 7 unit(s) not made in the lane | data/corpus/ironfang_invasion_ap117/spell/ | python3 scripts/book_lane.py run --id ironfang_invasion_ap117 --pcgen-path pathfinder/paizo/adventure_path/ironfang_invasion/ap117 (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4, 5, 6, 7, 8, 9] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/adventure_path/ironfang_invasion/ap117/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/adventure_path/ironfang_invasion/ap117"/*.pcc
