# E3.1 — License sort of every other publisher and game system (CODEX-30)

Research only. Read-only on the PCGen data. Nothing here is ingested (`decisions.md` D-4: "For this package: nothing from
another publisher is ingested").

**Source.** The pinned PCGen oracle, `scripts/pcgen-oracle-pin.env` `PCGEN_ORACLE_SHA=7f818006e371188e5717fd18d74d18a420747fc6`;
checkout HEAD checked with `git -C "$PCGEN_REPO_DIR" rev-parse HEAD` → `7f818006e371188e5717fd18d74d18a420747fc6` (on pin).
Paths below are relative to `$PCGEN_CORPUS_ROOT` (`$PCGEN_REPO_DIR/data`); `file:N` is the line number.

**Rules applied (`decisions.md` D-4, operator 2026-12-09, as written).**
1. Unclear and in PCGen → **OGL**.
2. Not OGL only on something very obvious in the PCGen files. The obvious signals used: an explicit `ISOGL:NO` line, or a
   named non-OGL licence line (Creative Commons, Paizo Community Use Policy *instead of* an OGL block).
3. Data sets users add to PCGen that PCGen does not ship → **not OGL**.

**Destinations.** OGL → this repo, **pack model**, later (not before the pack model is ready; D-4). Not OGL → **private repo**.
Paizo-published folders other than `pathfinder/paizo` are also sorted; their OGL part is Paizo's own open content, which this
repo already takes directly (PF as today, SF as SD-37 did), so they read "this repo (Paizo, direct)".

**How each row was derived.** Per folder, every `.pcc` was sorted into `ISOGL:YES`, `ISOGL:NO`, or no `ISOGL:` line, and checked
for an "Open Game License" `COPYRIGHT` line:

```sh
cd "$PCGEN_CORPUS_ROOT"
for d in <folder>; do f=$(find $d -name '*.pcc'); echo "$d pcc=$(echo "$f" | wc -l) \
  yes=$(grep -l 'ISOGL:YES' $f | wc -l) no=$(grep -l 'ISOGL:NO' $f | wc -l) noflag=$(grep -L 'ISOGL:' $f | wc -l) \
  ogltext=$(grep -l -i 'Open Game License' $f | wc -l)"; done
grep -rn --include='*.pcc' 'ISOGL:NO' .          # every explicit not-OGL flag
find . -name '*.pcc' -print0 | xargs -0 grep -L 'ISOGL:'   # every unflagged .pcc
grep -rn --include='*.pcc' -E '^(ISLICENSED|LICENSE):' . | grep -v '^./pathfinder/paizo'   # extra licence lines
```

The counts in the "pcc (yes/no/none)" column are that loop's output; the denominator is the folder's `.pcc` count.

## Table 1 — Publisher folders under `data/pathfinder` (minus `paizo`)

`ls "$PCGEN_REPO_DIR/data/pathfinder" | grep -v paizo | wc -l` → **16**. All 16 are rows.

| # | Folder | Publisher (`PUBNAMELONG`) | pcc (yes/no/none of total) | Goes to | Why | PCGen file that shows it |
|---|---|---|---|---|---|---|
| 1 | `4_winds_fantasy_gaming` | 4 Winds Fantasy Gaming | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/4_winds_fantasy_gaming/book_of_arcane_magic/_boam.pcc:20` `ISOGL:YES`; `:25` OGL v1.0a |
| 2 | `alluria_publishing` | Alluria Publishing | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/alluria_publishing/remarkable_races/_remarkable_races.pcc:18` `ISOGL:YES`; `:26` OGL v1.0 |
| 3 | `ascension_games` | Ascension Games | 2/0/0 of 2 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/ascension_games/path_of_iron/path_of_iron.pcc:26` `ISOGL:YES`; `:37` OGL v1.0 |
| 4 | `dreamscarred_press` | Dreamscarred Press | 4/0/0 of 4 | OGL: this repo, pack model (see §Closing, Q1: `ultimate_psionics` is already ingested directly) | flagged OGL, OGL block present in all 4; the Community Use Policy line in `psionics_unleashed` sits beside `ISOGL:YES` and an OGL block, so it is not an obvious not-OGL signal | `pathfinder/dreamscarred_press/path_of_war/_path_of_war.pcc:18` `ISOGL:YES`; `:29` OGL v1.0a; `pathfinder/dreamscarred_press/psionics_unleashed/*.pcc:18` `ISOGL:YES`, `:22` Community Use Policy |
| 5 | `everyman_gaming` | Everyman Gaming | 3/0/0 of 3 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/everyman_gaming/dragon_companion_handbook/_dragon_companion_handbook.pcc:18` `ISOGL:YES`; `:29` OGL |
| 6 | `homebrew` | My Homebrew (template) | 0/1/0 of 1 | **Not OGL: private repo** | explicit `ISOGL:NO`; it is the empty template for a user's own campaign data (D-4 rule 3) | `pathfinder/homebrew/my_homebrew/my__campaign.pcc:16` `ISOGL:NO` |
| 7 | `kobold_press` | Kobold Press | 1/0/1 of 2 | OGL: this repo, pack model | 1 flagged OGL; the unflagged one carries an OGL block → unclear → OGL (rule 1) | `pathfinder/kobold_press/divine_favor_cleric/_divine_favor_cleric.pcc:18` `ISOGL:YES`; `pathfinder/kobold_press/advanced_feats/visions_of_the_oracle/_visions_of_the_oracle.pcc:21` OGL (no `ISOGL:` line) |
| 8 | `legendary_games` | Legendary Games | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/legendary_games/ap_plugins/treasury_of_the_pharaohs/_treasury_ot_pharaohs.pcc:18` `ISOGL:YES`; `:19` OGL |
| 9 | `minotaur_games` | Minotaur Games | 2/0/0 of 2 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/minotaur_games/monster_focus_skeletons/monster_focus_skeletons.pcc:18` `ISOGL:YES`; `:28` OGL |
| 10 | `pcgen` | PCGen Open Source Team | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL; a PCGen-team renamer data set over OGL content | `pathfinder/pcgen/renamer/pcgen_ogc_renamer.pcc:15` `ISOGL:YES`; `:16` OGL v1.0a |
| 11 | `pfsrd_publishing` | d20pfsrd.com Publishing | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/pfsrd_publishing/blood_and_steel/book_2_the_ninja/_book_2_the_ninja.pcc:14` `ISOGL:YES`; `:24` OGL |
| 12 | `rite_publishing` | Rite Publishing | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present (Community Use line beside it, not obvious) | `pathfinder/rite_publishing/101_1st_Lvl_Spells/1011stlevelspells.pcc:18` `ISOGL:YES`; `:19` OGL v1.0a |
| 13 | `storm_bunny_studios` | Storm Bunny Studios | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/storm_bunny_studios/the_gun_priest/_the_gun_priest.pcc:19` `ISOGL:YES`; `:31` OGL v1.0a |
| 14 | `super_genius_games` | Super Genius Games | 5/0/0 of 5 | OGL: this repo, pack model | flagged OGL, OGL block present (Community Use line in one, beside the OGL block, not obvious) | `pathfinder/super_genius_games/adventurers_handbook/sggah.pcc:16` `ISOGL:YES`; `:26` OGL v1.0a |
| 15 | `total_party_kill_games` | Total Party Kill Games | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `pathfinder/total_party_kill_games/feats_of_legend_20_alcohol_feats/_feats_of_legends_20_alcohol_feats.pcc:16` `ISOGL:YES`; `:17` OGL |
| 16 | `tripod_machine` | Tripod Machine | 0/0/1 of 1 | OGL: this repo, pack model | no `ISOGL:` line but a full OGL block → unclear → OGL (rule 1) | `pathfinder/tripod_machine/oracle's_curse/_oracle's_curse.pcc:20` OGL v1.0, `:21` OGL v1.0a |

Table 1 tally: 15 OGL, 1 not OGL (`homebrew`). `pathfinder/paizo` is this package's own subject and not a row.

## Table 2 — Game system folders under `data`

`ls "$PCGEN_REPO_DIR/data" | wc -l` → **23** entries. **16 rows** below + **7 left out** (next section) = 23.
A system folder holds many publishers; the row sorts the folder and names every exception inside it.

| # | Folder | Publishers (subfolders) | pcc (yes/no/none of total) | Goes to | Why | PCGen file that shows it |
|---|---|---|---|---|---|---|
| 1 | `35e` | 35 subfolders (`ls 35e \| wc -l`), e.g. Alderac, Mongoose, Necromancer, Wizards of the Coast; also `35e/paizo` (29 flagged) | 139/1/2 of 142 | OGL: this repo, pack model — **except `35e/homebrew`: not OGL, private repo** | 34 of 35 publisher subfolders flagged OGL; the 2 unflagged (`paradigm_concepts`) carry OGL blocks → OGL (rule 1); the one `ISOGL:NO` is the empty homebrew template. 16 `.pcc` carry `ISLICENSED:YES` (`grep -rl --include='*.pcc' '^ISLICENSED:YES' 35e \| wc -l`): a PI or permission notice beside `ISOGL:YES` or, in the 2 Arcanis files, beside an OGL block (`moa.pcc:14-17`) — unclear at most, so OGL | `35e/12_to_midnight/50_new_ways_to_blow_things_up/50newwaystoblowthingsup.pcc:18` `ISOGL:YES`; `35e/paradigm_concepts/arcanis/magic_of_arcanis/moa.pcc:17` OGL (unflagged); `35e/homebrew/my_homebrew/my__campaign.pcc:18` `ISOGL:NO` |
| 2 | `3e` | 19 subfolders, e.g. Atlas Games, Fantasy Flight, Malhavoc, Wizards of the Coast | 85/0/1 of 86 | OGL: this repo, pack model | flagged OGL; the 1 unflagged (`paradigm_concepts/arcanis/codex_arcanis`) carries an OGL block → OGL; `ISLICENSED:YES` lines (Bastion, Battlefield, Malhavoc, Sword and Sorcery) name PI permissions next to `ISOGL:YES` | `3e/alderac_entertainment_group/dragons/dragons.pcc:18` `ISOGL:YES`, `:19` OGL v1.0; `3e/paradigm_concepts/arcanis/codex_arcanis/codexarcanis.pcc:19` OGL v1.0 |
| 3 | `5e` | `wizards_of_the_coast` (SRD 5.0 + universal rules) | 0/0/2 of 2 | OGL: this repo, pack model | no `ISOGL:` line in either `.pcc`; the SRD folder ships the OGL text → unclear → OGL (rule 1) | `5e/wizards_of_the_coast/srd5/OGL.txt:46` "OPEN GAME LICENSE Version 1.0a"; `5e/wizards_of_the_coast/srd5/_system_reference_document_5.0.pcc:22` `#INFOTEXT:OGL.txt` |
| 4 | `darwins_world_2` | `rpg_objects` | 2/0/0 of 2 | OGL: this repo, pack model | flagged OGL, OGL block present | `darwins_world_2/rpg_objects/darwins_world_2/survivors_guide/dw2_survivorsguide.pcc:8` `ISOGL:YES`; `:18` OGL |
| 5 | `deadlands` | `pinnacle_entertainment` (d20 edition) | 5/0/0 of 5 | OGL: this repo, pack model | flagged OGL, OGL block present | `deadlands/pinnacle_entertainment/deadlands/deadlands_d20/deadlands.pcc:18` `ISOGL:YES`; `:19` OGL v1.0 |
| 6 | `fantasy_craft` | `crafty_games` (free demo) | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present; `ISLICENSED:YES` beside it | `fantasy_craft/crafty_games/core_rulebook_demo/fantasycraft_free_demo.pcc:22` `ISOGL:YES`; `:25` OGL v1.0a |
| 7 | `gaslight` | `battlefield_press` | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `gaslight/battlefield_press/gaslight/gaslight_players_guide_2nd/gaslight.pcc:18` `ISOGL:YES`; `:108` OGL |
| 8 | `homebrew` | `conversion_support`, `my_pathfinder_campaign` | 1/1/0 of 2 | **Split.** `conversion_support`: OGL, this repo, pack model. `my_pathfinder_campaign`: **not OGL, private repo** | `conversion_support` is a PCGen conversion set flagged OGL; `my_pathfinder_campaign` is the empty user-campaign template, explicit `ISOGL:NO` (rules 2, 3) | `homebrew/conversion_support/conversion_support.pcc:10` `ISOGL:YES`; `homebrew/my_pathfinder_campaign/_my_pathfinder_campaign.pcc:16` `ISOGL:NO` |
| 9 | `killshot` | `broken_ruler_games` | 0/1/0 of 1 | **Not OGL: private repo** | explicit `ISOGL:NO` and a named Creative Commons BY-SA 3.0 licence instead of the OGL — very obvious (rule 2) | `killshot/broken_ruler_games/killshot/killshot.pcc:16` `ISOGL:NO`; `:24` creativecommons.org/licenses/by-sa/3.0 |
| 10 | `modern` | 9 subfolders, e.g. RPG Objects, Wizards of the Coast (MSRD) | 55/0/0 of 55 | OGL: this repo, pack model | all flagged OGL; 2 `ISLICENSED:YES` (Blue Devil, Mythic Dream) name trademark/PI permissions beside `ISOGL:YES` | `modern/battlefield_press/pulp_fantasy/pulp_fantasy_rpg/pulpfantasy.pcc:19` `ISOGL:YES`; `:20` OGL v1.0 |
| 11 | `pathfinder_2e` | `core_rulebook` (Paizo Inc.) | 1/0/0 of 1 | OGL: this repo (Paizo, direct) | Paizo, flagged OGL, OGL block present; status ALPHA | `pathfinder_2e/core_rulebook/_.pcc:19` `ISOGL:YES`; `:30` OGL v1.0a |
| 12 | `pathfinder_pfs` | `paizo` (organized play) | 5/15/0 of 20 | **Split.** 5 rules sets (guide, core assumption, complete, guild guide, traits web enhancement): OGL, this repo (Paizo, direct). 15 chronicle-sheet sets: **not OGL, private repo** | the chronicle sheets carry explicit `ISOGL:NO`, no OGL block, and state use under Paizo's Community Use Policy — very obvious (rule 2) | `pathfinder_pfs/paizo/pathfinder_society/organized_play/_guide_to_pathfinder_society_organized_play.pcc:20` `ISOGL:YES`; `pathfinder_pfs/paizo/pathfinder_society/pfs_chronicle_sheets/pfs_chronicle_sheets.pcc:20` `ISOGL:NO`, `:22` Community Use Policy |
| 13 | `sagaborn_rpg` | `lone_wanderer_entertainment` | 1/0/0 of 1 | OGL: this repo, pack model | flagged OGL, OGL block present | `sagaborn_rpg/lone_wanderer_entertainment/campaign/_sagaborn.pcc:18` `ISOGL:YES`; `:32` OGL v1.0a |
| 14 | `sidewinder` | `doghouse_rules` | 2/0/0 of 2 | OGL: this repo, pack model | flagged OGL, OGL block present | `sidewinder/doghouse_rules/fort_griffin_echo/volume1number1/fge-1-1.pcc:18` `ISOGL:YES`; `:19` OGL v1.0a |
| 15 | `spycraft` | `crafty_games` | 2/0/0 of 2 | OGL: this repo, pack model | flagged OGL, OGL block present | `spycraft/crafty_games/spycraft/shadowforce_archer/shadowforce_archer.pcc:17` `ISOGL:YES`; `:18` OGL v1.0 |
| 16 | `starfinder` | `paizo` (11), `lpj_design` (1) | 1/0/11 of 12 | `paizo`: OGL, this repo (Paizo, direct; SF already shipped). `lpj_design`: OGL, this repo, pack model | only `master_loader.pcc` is flagged; 11 of 12 carry an OGL block, the 12th (`paizo/core/_society/_.pcc`) has neither flag nor block but is a Paizo SF society add-on → unclear → OGL (rule 1). The Community Use line in the Paizo files sits beside the OGL block, not obvious | `starfinder/paizo/master_loader.pcc:19` `ISOGL:YES`; `starfinder/paizo/core/_starfinder_core_rulebook.pcc:22` OGL v1.0a; `starfinder/lpj_design/infinite_space/themes/theme_outlaw_crew/_lpj9304.pcc:24` OGL v1.0a |

Table 2 tally: 12 OGL whole folder (`35e` with one sub-exception), 1 not OGL (`killshot`), 2 split (`homebrew`, `pathfinder_pfs`), and
`starfinder` OGL in both parts = 16.

## Left out of Table 2 (7), each named

| Entry | Kind | Reason |
|---|---|---|
| `pathfinder` | system folder | Expanded into Table 1 (its 16 non-Paizo publisher folders); its `paizo` folder is this package's own subject (D-4 "Paizo OGL only"). |
| `_universal` | shared | 2 `.lst` files (`races.lst`, `datacontrols_no_align.lst`) loaded by PF and SF `.pcc` files; no `.pcc`, no publisher. Goes wherever its loader goes. |
| `_images` | shared | 9 image files (`find _images -type f \| wc -l`), no data set. Art never enters this repo. |
| `publisher_logos` | shared | 26 logo files (`find publisher_logos -type f \| wc -l`), no data set. Art never enters this repo. |
| `customsources` | tooling | 1 file, `readme-customsources.txt:1` "This is where PCGen saves LST Editor created custom sources." Ships empty; anything a user saves there is a data set PCGen does not ship → **not OGL** by D-4 rule 3, if it ever appears. |
| `zen_test` | tooling | PCGen's own test data sets: `STATUS:TESTONLY` (`zen_test/pcgen_test_advanced/pcgen_test_advanced.pcc:7`), a `.pcg` test character, broken-link cases. Not a publisher or game. |
| `readme.md` | file | Not a folder. |

**Row count check.**
```
ls "$PCGEN_REPO_DIR/data/pathfinder" | grep -v paizo | wc -l   → 16 = Table 1 rows (16) + left out (0)
ls "$PCGEN_REPO_DIR/data" | wc -l                              → 23 = Table 2 rows (16) + left out (7)
awk '/^## Table 1/{t=1} /^## Table 2/{t=2} /^## Left out/{t=3} /^## Closing/{t=0} t && /^\| [0-9a-z_`]/ && !/^\| #/ && !/^\| Entry/{n[t]++} END{print n[1], n[2], n[3]}' license-sort.md   → 16 16 7
```

**Overall.** Rows: 32 (16 + 16). Not OGL, whole or in part: 4 of 32 (`pathfinder/homebrew`, `homebrew` part, `killshot`,
`pathfinder_pfs` chronicle sheets) plus the `35e/homebrew` sub-folder. Every not-OGL call rests on an explicit `ISOGL:NO` line; the
only folder with a named non-OGL licence is `killshot`. Unflagged `.pcc` files: 24 across all of `data`
(`find . -name '*.pcc' -print0 | xargs -0 grep -L 'ISOGL:' | wc -l`), of which 3 are in `pathfinder/paizo` (not sorted here) and 3
in `zen_test` (left out); every one of the other 18 carries an OGL block or ships beside an OGL text, except
`starfinder/paizo/core/_society/_.pcc` (neither; Paizo SF add-on, unclear), so rule 1 sorts all 18 OGL.

## Does not cover (AGENTS.md rule 7)

- Only the `.pcc` header lines were read (flags, `COPYRIGHT`, `INFOTEXT`, `LICENSE`). A licence stated only in a `.lst` file or in a
  linked permission `.htm` (`LICENSE:FILE=…`) was not read; those 8 lines (`grep -rn --include='*.pcc' 'LICENSE:FILE' . | wc -l`)
  all sit in files with `ISOGL:YES` and do not change the sort.
- The publishers' own published licences were not read (D-5: do not check OGL pages). The sort is what the PCGen files say.
- A system folder's verdict is per folder with named exceptions, not per book; a book inside an OGL folder with a PI-only part is a
  matter for the pack's own Cycle-0 trap-report when it is built.
- Data sets PCGen does not ship (user sources) are covered by rule 3 only; none exist in the checkout.

## Closing — does the new rule change the survey or the Dreamscarred Press gate? (neither file is changed here)

**`docs/governance/third-party-tier-licensing-survey.md`: no change needed.** Its five systems (§4 table) are not in the PCGen data:
none of the 23 `ls data` entries is one of them, so D-4's "unclear and in PCGen = OGL" default does not reach them, and the survey's
"read the actual licence text" method still governs them. Its §1 sentence that the Dreamscarred precedent "extended the same
pattern" (direct ingest) to a non-Paizo publisher is now historical for new work: D-4 sends new OGL publishers to the pack model.
That is the question below, not a separate one.

**Dreamscarred Press gate (overlay §9; SD-28 §18): the rule changes it.** The gate puts `dreamscarred_press/ultimate_psionics/` in
scope for direct ingest in this repo, and it is ingested: `git ls-files | grep -i -c ultimate_psionics` → 7243 files (under
`data/corpus`, `data/sheet_rules`, `data/class_feature_grants`, `data/rules_tables`, `src/rules_core/rules_catalog`). D-4 says OGL
publishers "may live in this repo but must use the pack model". The three other Dreamscarred folders (`path_of_war`,
`psionics_expanded`, `psionics_unleashed`) are OGL rows here and would go to the pack model.

**Q1 (`needs-todd`, decided without the operator, may be overturned).** Context: D-4 says other OGL publishers use the pack model;
Ultimate Psionics was ingested directly under the older gate; D-4 also says this package ingests nothing from another publisher.
Options: (A) keep Ultimate Psionics where it is (grandfathered), and the gate reads "new Dreamscarred data only through the pack
model"; (B) move Ultimate Psionics into a pack when the pack model is ready; (C) remove it from the repo now.
**Pick: A** — it changes no shipped file, keeps the players' psionics sheets working, and loses nothing if the operator later
chooses B. Neither the overlay nor the survey is edited by this card.
