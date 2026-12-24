---
title: STC-50 — content-unit inventory (the book table)
artifact_type: content-unit-inventory
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — content-unit inventory

The unit is a **book lane**: one book folder of the pinned PCGen data (`scripts/pcgen-oracle-pin.env`,
`PCGEN_ORACLE_SHA=7f818006e3`) that no row of `BOOK_DIRS` holds. An adventure path gives one lane per part sub-folder.

## 1. Counts (re-derived 2026-12-22 at `3adefc496c`, PCGen at the pin)

| Figure | Value | Command |
|---|---|---|
| Book folders under `pathfinder/paizo` | 158 | `cd "$PCGEN_CORPUS_ROOT" && find pathfinder/paizo -mindepth 2 -maxdepth 2 -type d \| wc -l` |
| Rows of `BOOK_DIRS` | 50 (49 under `paizo`, 1 other publisher) | `sed -n '/pub const BOOK_DIRS/,/\]);/p' crates/codex-ingest/src/pcgen_import/system_books.rs \| grep -c '"pathfinder/'` |
| Held corpus folders | 51 (the 50 rows + `beastiary`, which has no row) | `ls data/corpus \| wc -l` |
| Untouched folders | 109 = 71 player + 17 setting + 20 adventure path + 1 card deck | `artifacts/book_table.py` (stderr line), and `comm -23` of the two lists above |
| **Lanes** | **129 = 88 player and setting books + 41 adventure path parts** | `python3 docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/book_table.py` (stderr line) |
| Adventure path part folders | 41 in the 20 adventure path folders (all 20 untouched), each part with its own `.pcc` | `cd "$PCGEN_CORPUS_ROOT" && find pathfinder/paizo/adventure_path -mindepth 2 -maxdepth 2 -type d ! -name _pfs \| wc -l` |
| `.lst` lines over all lanes | 37,763 (smallest 0, largest 1,307) | the script's stderr line; per row: `find "$PCGEN_CORPUS_ROOT/<path>" -name '*.lst' -not -path '*/_pfs/*' -exec cat {} + \| wc -l` |
| Batches | 13: 1–9 player and setting (10 each, batch 9 has 8), 10–13 adventure path parts (10, 10, 10, 11) | the table's batch column |
| Lanes that need another lane | 7 (all in the same or a later batch than what they need; the script asserts it) | `awk -F'\|' '$7 !~ /^ *- *$/' ` over §2 |

**Correction to the intake.** The scout counted 46 adventure path parts. That count took the 46 `.pcc` files, and 5 of
them are `_pfs` sub-folders, not parts: `find "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/adventure_path -path '*/_pfs/*' -name '*.pcc' | wc -l`
prints 5. The table has 41 parts.

**Not covered by these counts.** `.lst` lines are a size, not a record count (a line may be a comment or a `.MOD`).
`needs` reads only `PRECAMPAIGN ... INCLUDES=` lines; `INCLUDESBOOKTYPE=` and the held books are left out, because a
held book is already in the core. One lane, `blood_of_the_ancients`, has a `.pcc` and no `.lst` file: its manifest
holds zero kinds and its check proves only that.

## 2. The book table

Columns: lane number; id (the data folder name, `data/corpus/<id>/`); PCGen path; kind; `.lst` lines; the lanes it needs;
batch; card (`youtrack.md §3` loop). Pilot lanes (card P0): rows 10 (`dragon_empires_gazetteer`, the median size, 289)
and 15 (`pathfinder_society_field_guide`, the largest, 1,307).

| # | id | PCGen path | kind | .lst lines | needs | batch | card |
|---|---|---|---|---|---|---|---|
| 1 | andoran_birthplace_of_freedom | `pathfinder/paizo/campaign_setting/andoran_birthplace_of_freedom` | setting | 414 | - | 1 | CODEX-223 |
| 2 | aquatic_adventures | `pathfinder/paizo/campaign_setting/aquatic_adventures` | setting | 478 | - | 1 | CODEX-224 |
| 3 | artifacts_and_legends | `pathfinder/paizo/campaign_setting/artifacts_and_legends` | setting | 238 | - | 1 | CODEX-225 |
| 4 | chronicle_of_the_righteous | `pathfinder/paizo/campaign_setting/chronicle_of_the_righteous` | setting | 663 | - | 1 | CODEX-226 |
| 5 | cities_of_golarion | `pathfinder/paizo/campaign_setting/cities_of_golarion` | setting | 42 | - | 1 | CODEX-227 |
| 6 | city_of_strangers | `pathfinder/paizo/campaign_setting/city_of_strangers` | setting | 86 | - | 1 | CODEX-228 |
| 7 | classic_treasures_revisited | `pathfinder/paizo/campaign_setting/classic_treasures_revisited` | setting | 100 | - | 1 | CODEX-229 |
| 8 | dark_markets | `pathfinder/paizo/campaign_setting/dark_markets` | setting | 227 | - | 1 | CODEX-230 |
| 9 | distant_worlds | `pathfinder/paizo/campaign_setting/distant_worlds` | setting | 145 | - | 1 | CODEX-231 |
| 10 | dragon_empires_gazetteer | `pathfinder/paizo/campaign_setting/dragon_empires_gazetteer` | setting | 289 | - | 1 | CODEX-232 |
| 11 | dungeons_of_golarion | `pathfinder/paizo/campaign_setting/dungeons_of_golarion` | setting | 195 | - | 2 | CODEX-233 |
| 12 | faction_guide | `pathfinder/paizo/campaign_setting/faction_guide` | setting | 217 | - | 2 | CODEX-234 |
| 13 | guide_to_the_river_kingdoms | `pathfinder/paizo/campaign_setting/guide_to_the_river_kingdoms` | setting | 103 | - | 2 | CODEX-235 |
| 14 | heart_of_the_jungle | `pathfinder/paizo/campaign_setting/heart_of_the_jungle` | setting | 172 | - | 2 | CODEX-236 |
| 15 | pathfinder_society_field_guide | `pathfinder/paizo/campaign_setting/pathfinder_society_field_guide` | setting | 1307 | - | 2 | CODEX-237 |
| 16 | rival_guide | `pathfinder/paizo/campaign_setting/rival_guide` | setting | 86 | - | 2 | CODEX-238 |
| 17 | seekers_of_secrets | `pathfinder/paizo/campaign_setting/seekers_of_secrets` | setting | 822 | - | 2 | CODEX-239 |
| 18 | agents_of_evil | `pathfinder/paizo/player_companion/agents_of_evil` | player | 261 | - | 2 | CODEX-240 |
| 19 | alchemy_manual | `pathfinder/paizo/player_companion/alchemy_manual` | player | 244 | - | 2 | CODEX-241 |
| 20 | andoran_spirit_of_liberty | `pathfinder/paizo/player_companion/andoran_spirit_of_liberty` | player | 235 | - | 2 | CODEX-242 |
| 21 | arcane_anthology | `pathfinder/paizo/player_companion/arcane_anthology` | player | 338 | - | 3 | CODEX-243 |
| 22 | armor_masters_handbook | `pathfinder/paizo/player_companion/armor_masters_handbook` | player | 466 | - | 3 | CODEX-244 |
| 23 | bastards_of_golarion | `pathfinder/paizo/player_companion/bastards_of_golarion` | player | 366 | - | 3 | CODEX-245 |
| 24 | black_markets | `pathfinder/paizo/player_companion/black_markets` | player | 747 | - | 3 | CODEX-246 |
| 25 | blood_of_angels | `pathfinder/paizo/player_companion/blood_of_angels` | player | 545 | - | 3 | CODEX-247 |
| 26 | blood_of_fiends | `pathfinder/paizo/player_companion/blood_of_fiends` | player | 579 | - | 3 | CODEX-248 |
| 27 | blood_of_shadows | `pathfinder/paizo/player_companion/blood_of_shadows` | player | 632 | - | 3 | CODEX-249 |
| 28 | blood_of_the_ancients | `pathfinder/paizo/player_companion/blood_of_the_ancients` | player | 0 | - | 3 | CODEX-250 |
| 29 | blood_of_the_elements | `pathfinder/paizo/player_companion/blood_of_the_elements` | player | 194 | - | 3 | CODEX-251 |
| 30 | blood_of_the_moon | `pathfinder/paizo/player_companion/blood_of_the_moon` | player | 402 | - | 3 | CODEX-252 |
| 31 | blood_of_the_night | `pathfinder/paizo/player_companion/blood_of_the_night` | player | 207 | - | 4 | CODEX-253 |
| 32 | champions_of_balance | `pathfinder/paizo/player_companion/champions_of_balance` | player | 398 | - | 4 | CODEX-254 |
| 33 | champions_of_corruption | `pathfinder/paizo/player_companion/champions_of_corruption` | player | 307 | - | 4 | CODEX-255 |
| 34 | champions_of_purity | `pathfinder/paizo/player_companion/champions_of_purity` | player | 243 | - | 4 | CODEX-256 |
| 35 | cheliax_empire_of_devils | `pathfinder/paizo/player_companion/cheliax_empire_of_devils` | player | 186 | - | 4 | CODEX-257 |
| 36 | cohorts_and_companions | `pathfinder/paizo/player_companion/cohorts_and_companions` | player | 267 | - | 4 | CODEX-258 |
| 37 | demon_hunters_handbook | `pathfinder/paizo/player_companion/demon_hunters_handbook` | player | 115 | - | 4 | CODEX-259 |
| 38 | dirty_tactics_toolbox | `pathfinder/paizo/player_companion/dirty_tactics_toolbox` | player | 532 | - | 4 | CODEX-260 |
| 39 | disciples_doctrine | `pathfinder/paizo/player_companion/disciples_doctrine` | player | 452 | - | 4 | CODEX-261 |
| 40 | divine_anthology | `pathfinder/paizo/player_companion/divine_anthology` | player | 549 | - | 4 | CODEX-262 |
| 41 | dragon_empires_primer | `pathfinder/paizo/player_companion/dragon_empires_primer` | player | 709 | - | 5 | CODEX-263 |
| 42 | dragonslayers_handbook | `pathfinder/paizo/player_companion/dragonslayers_handbook` | player | 391 | - | 5 | CODEX-264 |
| 43 | dungeoneers_handbook | `pathfinder/paizo/player_companion/dungeoneers_handbook` | player | 250 | - | 5 | CODEX-265 |
| 44 | dwarves_of_golarion | `pathfinder/paizo/player_companion/dwarves_of_golarion` | player | 202 | - | 5 | CODEX-266 |
| 45 | elemental_masters_handbook | `pathfinder/paizo/player_companion/elemental_masters_handbook` | player | 706 | - | 5 | CODEX-267 |
| 46 | elves_of_golarion | `pathfinder/paizo/player_companion/elves_of_golarion` | player | 140 | - | 5 | CODEX-268 |
| 47 | faiths_and_philosophies | `pathfinder/paizo/player_companion/faiths_and_philosophies` | player | 341 | - | 5 | CODEX-269 |
| 48 | faiths_of_balance | `pathfinder/paizo/player_companion/faiths_of_balance` | player | 209 | - | 5 | CODEX-270 |
| 49 | faiths_of_corruption | `pathfinder/paizo/player_companion/faiths_of_corruption` | player | 224 | - | 5 | CODEX-271 |
| 50 | faiths_of_purity | `pathfinder/paizo/player_companion/faiths_of_purity` | player | 133 | - | 5 | CODEX-272 |
| 51 | familiar_folio | `pathfinder/paizo/player_companion/familiar_folio` | player | 905 | - | 6 | CODEX-273 |
| 52 | giant_hunters_handbook | `pathfinder/paizo/player_companion/giant_hunters_handbook` | player | 274 | - | 6 | CODEX-274 |
| 53 | gnomes_of_golarion | `pathfinder/paizo/player_companion/gnomes_of_golarion` | player | 148 | - | 6 | CODEX-275 |
| 54 | goblins_of_golarion | `pathfinder/paizo/player_companion/goblins_of_golarion` | player | 211 | - | 6 | CODEX-276 |
| 55 | halflings_of_golarion | `pathfinder/paizo/player_companion/halflings_of_golarion` | player | 208 | - | 6 | CODEX-277 |
| 56 | harrow_handbook | `pathfinder/paizo/player_companion/harrow_handbook` | player | 274 | - | 6 | CODEX-278 |
| 57 | healers_handbook | `pathfinder/paizo/player_companion/healers_handbook` | player | 490 | - | 6 | CODEX-279 |
| 58 | heroes_of_the_high_court | `pathfinder/paizo/player_companion/heroes_of_the_high_court` | player | 508 | - | 6 | CODEX-280 |
| 59 | heroes_of_the_street | `pathfinder/paizo/player_companion/heroes_of_the_street` | player | 840 | - | 6 | CODEX-281 |
| 60 | heroes_of_the_wild | `pathfinder/paizo/player_companion/heroes_of_the_wild` | player | 446 | - | 6 | CODEX-282 |
| 61 | humans_of_golarion | `pathfinder/paizo/player_companion/humans_of_golarion` | player | 208 | - | 7 | CODEX-283 |
| 62 | inner_sea_primer | `pathfinder/paizo/player_companion/inner_sea_primer` | player | 380 | - | 7 | CODEX-284 |
| 63 | knights_of_the_inner_sea | `pathfinder/paizo/player_companion/knights_of_the_inner_sea` | player | 182 | - | 7 | CODEX-285 |
| 64 | kobolds_of_golarion | `pathfinder/paizo/player_companion/kobolds_of_golarion` | player | 405 | - | 7 | CODEX-286 |
| 65 | legacy_of_dragons | `pathfinder/paizo/player_companion/legacy_of_dragons` | player | 906 | - | 7 | CODEX-287 |
| 66 | legacy_of_the_first_world | `pathfinder/paizo/player_companion/legacy_of_the_first_world` | player | 653 | - | 7 | CODEX-288 |
| 67 | magic_tactics_toolbox | `pathfinder/paizo/player_companion/magic_tactics_toolbox` | player | 376 | - | 7 | CODEX-289 |
| 68 | magical_marketplace | `pathfinder/paizo/player_companion/magical_marketplace` | player | 319 | - | 7 | CODEX-290 |
| 69 | merchants_manifest | `pathfinder/paizo/player_companion/merchants_manifest` | player | 375 | - | 7 | CODEX-291 |
| 70 | monster_summoners_handbook | `pathfinder/paizo/player_companion/monster_summoners_handbook` | player | 376 | - | 7 | CODEX-292 |
| 71 | mythic_origins | `pathfinder/paizo/player_companion/mythic_origins` | player | 190 | - | 8 | CODEX-293 |
| 72 | orcs_of_golarion | `pathfinder/paizo/player_companion/orcs_of_golarion` | player | 185 | - | 8 | CODEX-294 |
| 73 | pathfinder_society_primer | `pathfinder/paizo/player_companion/pathfinder_society_primer` | player | 277 | - | 8 | CODEX-295 |
| 74 | paths_of_the_righteous | `pathfinder/paizo/player_companion/paths_of_the_righteous` | player | 767 | - | 8 | CODEX-296 |
| 75 | people_of_the_north | `pathfinder/paizo/player_companion/people_of_the_north` | player | 222 | - | 8 | CODEX-297 |
| 76 | people_of_the_stars | `pathfinder/paizo/player_companion/people_of_the_stars` | player | 297 | - | 8 | CODEX-298 |
| 77 | pirates_of_the_inner_sea | `pathfinder/paizo/player_companion/pirates_of_the_inner_sea` | player | 285 | - | 8 | CODEX-299 |
| 78 | qadira_gateway_to_the_east | `pathfinder/paizo/player_companion/qadira_gateway_to_the_east` | player | 358 | - | 8 | CODEX-300 |
| 79 | quests_and_campaigns | `pathfinder/paizo/player_companion/quests_and_campaigns` | player | 188 | - | 8 | CODEX-301 |
| 80 | ranged_tactics_toolbox | `pathfinder/paizo/player_companion/ranged_tactics_toolbox` | player | 323 | - | 8 | CODEX-302 |
| 81 | sargava_the_lost_colony | `pathfinder/paizo/player_companion/sargava_the_lost_colony` | player | 236 | - | 9 | CODEX-303 |
| 82 | spymasters_handbook | `pathfinder/paizo/player_companion/spymasters_handbook` | player | 223 | - | 9 | CODEX-304 |
| 83 | taldor_echoes_of_glory | `pathfinder/paizo/player_companion/taldor_echoes_of_glory` | player | 151 | - | 9 | CODEX-305 |
| 84 | undead_slayers_handbook | `pathfinder/paizo/player_companion/undead_slayers_handbook` | player | 403 | - | 9 | CODEX-306 |
| 85 | varisia_birthplace_of_legends | `pathfinder/paizo/player_companion/varisia_birthplace_of_legends` | player | 352 | - | 9 | CODEX-307 |
| 86 | weapon_masters_handbook | `pathfinder/paizo/player_companion/weapon_masters_handbook` | player | 448 | - | 9 | CODEX-308 |
| 87 | people_of_the_river | `pathfinder/paizo/player_companion/people_of_the_river` | player | 429 | inner_sea_primer | 9 | CODEX-309 |
| 88 | people_of_the_sands | `pathfinder/paizo/player_companion/people_of_the_sands` | player | 414 | inner_sea_primer | 9 | CODEX-310 |
| 89 | carrion_crown_players_guide | `pathfinder/paizo/adventure_path/carrion_crown/players_guide` | adventure path part | 27 | - | 10 | CODEX-311 |
| 90 | council_of_thieves_players_guide | `pathfinder/paizo/adventure_path/council_of_thieves/players_guide` | adventure path part | 28 | - | 10 | CODEX-312 |
| 91 | curse_of_the_crimson_throne_ap10 | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap10` | adventure path part | 128 | - | 10 | CODEX-313 |
| 92 | curse_of_the_crimson_throne_ap11 | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap11` | adventure path part | 98 | - | 10 | CODEX-314 |
| 93 | curse_of_the_crimson_throne_ap12 | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap12` | adventure path part | 45 | - | 10 | CODEX-315 |
| 94 | curse_of_the_crimson_throne_ap7 | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap7` | adventure path part | 378 | - | 10 | CODEX-316 |
| 95 | curse_of_the_crimson_throne_ap8 | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap8` | adventure path part | 560 | - | 10 | CODEX-317 |
| 96 | curse_of_the_crimson_throne_ap9 | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/ap9` | adventure path part | 82 | - | 10 | CODEX-318 |
| 97 | curse_of_the_crimson_throne_players_guide | `pathfinder/paizo/adventure_path/curse_of_the_crimson_throne/players_guide` | adventure path part | 116 | - | 10 | CODEX-319 |
| 98 | hells_rebels_players_guide | `pathfinder/paizo/adventure_path/hells_rebels/players_guide` | adventure path part | 63 | - | 10 | CODEX-320 |
| 99 | hells_vengeance_players_guide | `pathfinder/paizo/adventure_path/hells_vengeance/players_guide` | adventure path part | 41 | - | 11 | CODEX-321 |
| 100 | iron_gods_players_guide | `pathfinder/paizo/adventure_path/iron_gods/players_guide` | adventure path part | 69 | - | 11 | CODEX-322 |
| 101 | ironfang_invasion_players_guide | `pathfinder/paizo/adventure_path/ironfang_invasion/players_guide` | adventure path part | 19 | - | 11 | CODEX-323 |
| 102 | jade_regent_players_guide | `pathfinder/paizo/adventure_path/jade_regent/players_guide` | adventure path part | 27 | - | 11 | CODEX-324 |
| 103 | kingmaker_players_guide | `pathfinder/paizo/adventure_path/kingmaker/players_guide` | adventure path part | 83 | - | 11 | CODEX-325 |
| 104 | legacy_of_fire_players_guide | `pathfinder/paizo/adventure_path/legacy_of_fire/players_guide` | adventure path part | 203 | - | 11 | CODEX-326 |
| 105 | mummys_mask_mummys_mask_players_guide | `pathfinder/paizo/adventure_path/mummys_mask/mummys_mask_players_guide` | adventure path part | 43 | - | 11 | CODEX-327 |
| 106 | reign_of_winter_ap67 | `pathfinder/paizo/adventure_path/reign_of_winter/ap67` | adventure path part | 334 | - | 11 | CODEX-328 |
| 107 | reign_of_winter_players_guide | `pathfinder/paizo/adventure_path/reign_of_winter/players_guide` | adventure path part | 249 | - | 11 | CODEX-329 |
| 108 | rise_of_the_runelords_players_guide_ae | `pathfinder/paizo/adventure_path/rise_of_the_runelords/players_guide_ae` | adventure path part | 42 | - | 11 | CODEX-330 |
| 109 | rise_of_the_runelords_rise_of_the_runelords_ae | `pathfinder/paizo/adventure_path/rise_of_the_runelords/rise_of_the_runelords_ae` | adventure path part | 569 | - | 12 | CODEX-331 |
| 110 | ruins_of_azlant_players_guide | `pathfinder/paizo/adventure_path/ruins_of_azlant/players_guide` | adventure path part | 27 | - | 12 | CODEX-332 |
| 111 | second_darkness_ap13 | `pathfinder/paizo/adventure_path/second_darkness/ap13` | adventure path part | 637 | - | 12 | CODEX-333 |
| 112 | second_darkness_ap14 | `pathfinder/paizo/adventure_path/second_darkness/ap14` | adventure path part | 232 | - | 12 | CODEX-334 |
| 113 | second_darkness_ap15 | `pathfinder/paizo/adventure_path/second_darkness/ap15` | adventure path part | 245 | - | 12 | CODEX-335 |
| 114 | second_darkness_ap16 | `pathfinder/paizo/adventure_path/second_darkness/ap16` | adventure path part | 168 | - | 12 | CODEX-336 |
| 115 | second_darkness_ap17 | `pathfinder/paizo/adventure_path/second_darkness/ap17` | adventure path part | 183 | - | 12 | CODEX-337 |
| 116 | second_darkness_ap18 | `pathfinder/paizo/adventure_path/second_darkness/ap18` | adventure path part | 133 | - | 12 | CODEX-338 |
| 117 | second_darkness_players_guide | `pathfinder/paizo/adventure_path/second_darkness/players_guide` | adventure path part | 178 | - | 12 | CODEX-339 |
| 118 | serpents_skull_players_guide | `pathfinder/paizo/adventure_path/serpents_skull/players_guide` | adventure path part | 80 | - | 12 | CODEX-340 |
| 119 | shattered_star_ap61 | `pathfinder/paizo/adventure_path/shattered_star/ap61` | adventure path part | 131 | - | 13 | CODEX-341 |
| 120 | shattered_star_shattered_star_players_guide | `pathfinder/paizo/adventure_path/shattered_star/shattered_star_players_guide` | adventure path part | 88 | - | 13 | CODEX-342 |
| 121 | skull_and_shackles_players_guide | `pathfinder/paizo/adventure_path/skull_and_shackles/players_guide` | adventure path part | 35 | - | 13 | CODEX-343 |
| 122 | strange_aeons_players_guide | `pathfinder/paizo/adventure_path/strange_aeons/players_guide` | adventure path part | 14 | - | 13 | CODEX-344 |
| 123 | wrath_of_the_righteous_ap73 | `pathfinder/paizo/adventure_path/wrath_of_the_righteous/ap73` | adventure path part | 31 | - | 13 | CODEX-346 |
| 124 | wrath_of_the_righteous_players_guide | `pathfinder/paizo/adventure_path/wrath_of_the_righteous/players_guide` | adventure path part | 145 | - | 13 | CODEX-347 |
| 125 | ironfang_invasion_ap115 | `pathfinder/paizo/adventure_path/ironfang_invasion/ap115` | adventure path part | 41 | ironfang_invasion_players_guide | 13 | CODEX-348 |
| 126 | ironfang_invasion_ap116 | `pathfinder/paizo/adventure_path/ironfang_invasion/ap116` | adventure path part | 166 | ironfang_invasion_players_guide, weapon_masters_handbook | 13 | CODEX-349 |
| 127 | ironfang_invasion_ap117 | `pathfinder/paizo/adventure_path/ironfang_invasion/ap117` | adventure path part | 71 | ironfang_invasion_players_guide, weapon_masters_handbook | 13 | CODEX-350 |
| 128 | ironfang_invasion_ap118 | `pathfinder/paizo/adventure_path/ironfang_invasion/ap118` | adventure path part | 21 | ironfang_invasion_players_guide, weapon_masters_handbook | 13 | CODEX-351 |
| 129 | skull_and_shackles_ap55 | `pathfinder/paizo/adventure_path/skull_and_shackles/ap55` | adventure path part | 547 | skull_and_shackles_players_guide, pirates_of_the_inner_sea | 13 | CODEX-352 |
