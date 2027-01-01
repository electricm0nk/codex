# Lane faction_guide (CODEX-234)

Book id faction_guide; PCGen path pathfinder/paizo/campaign_setting/faction_guide; card CODEX-234.

## Kinds (jq .kinds data/corpus/faction_guide/book.json)
```
{
  "ability": {
    "excluded": {},
    "held": 10,
    "pcgen": 10
  },
  "equipment": {
    "excluded": {
      "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)": [
        "faction_guide:equipment:beguiling_bangles",
        "faction_guide:equipment:chest_of_preparedness",
        "faction_guide:equipment:crowcaller",
        "faction_guide:equipment:daring_dancers",
        "faction_guide:equipment:darkflare",
        "faction_guide:equipment:disk_of_ghol_gan",
        "faction_guide:equipment:eye_of_the_mantis",
        "faction_guide:equipment:guiding_vellum_1st_level",
        "faction_guide:equipment:guiding_vellum_2nd_level",
        "faction_guide:equipment:guiding_vellum_3rd_level",
        "faction_guide:equipment:guiding_vellum_4th_level",
        "faction_guide:equipment:guiding_vellum_5th_level",
        "faction_guide:equipment:guiding_vellum_6th_level",
        "faction_guide:equipment:guiding_vellum_7th_level",
        "faction_guide:equipment:guiding_vellum_8th_level",
        "faction_guide:equipment:guiding_vellum_9th_level",
        "faction_guide:equipment:home_stone",
        "faction_guide:equipment:ki_crystal",
        "faction_guide:equipment:midsummer_sickle",
        "faction_guide:equipment:poison_tears_of_perfection",
        "faction_guide:equipment:rod_utilitarian"
      ]
    },
    "held": 0,
    "pcgen": 21
  },
  "equipment_modifier": {
    "excluded": {
      "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)": [
        "faction_guide:equipment_modifier:deflecting",
        "faction_guide:equipment_modifier:drowscourge",
        "faction_guide:equipment_modifier:jarring",
        "faction_guide:equipment_modifier:material_nexavaran_steel",
        "faction_guide:equipment_modifier:nexavaran_steel",
        "faction_guide:equipment_modifier:special_quality_deflecting_armor",
        "faction_guide:equipment_modifier:special_quality_drowscourge_weapon",
        "faction_guide:equipment_modifier:special_quality_jarring_armor",
        "faction_guide:equipment_modifier:special_quality_vital_guard_armor",
        "faction_guide:equipment_modifier:vital_guard"
      ]
    },
    "held": 0,
    "pcgen": 10
  },
  "feat": {
    "excluded": {
      "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)": [
        "faction_guide:feat:advanced_defensive_combat_training",
        "faction_guide:feat:bloodstone_manhunter",
        "faction_guide:feat:calm_disposition",
        "faction_guide:feat:death_s_suitor",
        "faction_guide:feat:disassemble_magic_item",
        "faction_guide:feat:divine_deception",
        "faction_guide:feat:fast_crawl",
        "faction_guide:feat:fearsome_barricade",
        "faction_guide:feat:grand_master_performer",
        "faction_guide:feat:ki_diversity",
        "faction_guide:feat:let_them_come",
        "faction_guide:feat:master_performer_kitharodian_academy",
        "faction_guide:feat:nameless_servitor",
        "faction_guide:feat:old_cults_awakener",
        "faction_guide:feat:ominous_mien",
        "faction_guide:feat:silent_performer",
        "faction_guide:feat:touched_by_sacred_fire",
        "faction_guide:feat:verbose_performer",
        "faction_guide:feat:whispered_knowledge"
      ]
    },
    "held": 0,
    "pcgen": 19
  },
  "spell": {
    "excluded": {
      "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)": [
        "faction_guide:spell:arcane_reinforcement",
        "faction_guide:spell:canopic_conversion",
        "faction_guide:spell:chastise",
        "faction_guide:spell:hibernate",
        "faction_guide:spell:mark_of_blood",
        "faction_guide:spell:sotto_voce",
        "faction_guide:spell:summon_elemental_steed",
        "faction_guide:spell:tomb_legion",
        "faction_guide:spell:tripvine"
      ]
    },
    "held": 0,
    "pcgen": 9
  },
  "trait": {
    "excluded": {
      "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)": [
        "faction_guide:trait:trait_beast_of_the_society",
        "faction_guide:trait:trait_bellflower_tiller",
        "faction_guide:trait:trait_berserker_of_the_society",
        "faction_guide:trait:trait_blade_of_the_society",
        "faction_guide:trait:trait_coherent_rage",
        "faction_guide:trait:trait_convincing_liar",
        "faction_guide:trait:trait_defender_of_the_society",
        "faction_guide:trait:trait_defy_madness",
        "faction_guide:trait:trait_demon_slayer",
        "faction_guide:trait:trait_exalted_of_the_society",
        "faction_guide:trait:trait_faithful_feedback",
        "faction_guide:trait:trait_freed_slave",
        "faction_guide:trait:trait_greater_adept_of_the_society",
        "faction_guide:trait:trait_havoc_of_the_society",
        "faction_guide:trait:trait_honored_fist_of_the_society",
        "faction_guide:trait:trait_lucid_dreamer",
        "faction_guide:trait:trait_maestro_of_the_society",
        "faction_guide:trait:trait_necrotic_aura",
        "faction_guide:trait:trait_noble_savage",
        "faction_guide:trait:trait_savant",
        "faction_guide:trait:trait_second_tongue",
        "faction_guide:trait:trait_slippery",
        "faction_guide:trait:trait_st_clydwell_s_ward",
        "faction_guide:trait:trait_stalwart_of_the_society",
        "faction_guide:trait:trait_tar_baphon_s_whisper",
        "faction_guide:trait:trait_tracker_of_the_society",
        "faction_guide:trait:trait_trifler",
        "faction_guide:trait:trait_unnatural_presence",
        "faction_guide:trait:trait_witty_repartee"
      ]
    },
    "held": 0,
    "pcgen": 29
  }
}
```

## Needs
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
```

Run: 30.38 s wall, 104700 KB max. Check exit: 0 (lane check green).

## Todo entries
```
equipment: 21 unit(s) not made in the lane | data/corpus/faction_guide/equipment/ | python3 scripts/book_lane.py run --id faction_guide --pcgen-path pathfinder/paizo/campaign_setting/faction_guide (after the join's generators), then check
equipment_modifier: 10 unit(s) not made in the lane | data/corpus/faction_guide/equipment_modifier/ | python3 scripts/book_lane.py run --id faction_guide --pcgen-path pathfinder/paizo/campaign_setting/faction_guide (after the join's generators), then check
feat: 19 unit(s) not made in the lane | data/corpus/faction_guide/feat/ | python3 scripts/book_lane.py run --id faction_guide --pcgen-path pathfinder/paizo/campaign_setting/faction_guide (after the join's generators), then check
spell: 9 unit(s) not made in the lane | data/corpus/faction_guide/spell/ | python3 scripts/book_lane.py run --id faction_guide --pcgen-path pathfinder/paizo/campaign_setting/faction_guide (after the join's generators), then check
trait: 29 unit(s) not made in the lane | data/corpus/faction_guide/trait/ | python3 scripts/book_lane.py run --id faction_guide --pcgen-path pathfinder/paizo/campaign_setting/faction_guide (after the join's generators), then check
third-party COPYRIGHT line(s) [4, 5, 6, 7, 8, 9, 10, 11, 12] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/campaign_setting/faction_guide/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/faction_guide"/*.pcc
```

Scope check: clean (only data/corpus/faction_guide/ changed).
