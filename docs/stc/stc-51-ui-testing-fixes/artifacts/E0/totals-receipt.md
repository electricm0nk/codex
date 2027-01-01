# E0 — Measured totals of every operator sample (the package's first receipt)

Made by E0.3 (CODEX-442) on 2026-12-28, on this host, at `8541b40b881` (origin/tranche-51). Every figure below was
read from a fresh PCGen export and a fresh Codex import of that day. The samples stay in
`$HOME/workspace/outbox/codex/samples`; this file names them only by their gate labels:

| Gate label (sorted place) | Sample |
|---|---|
| `operator-1` | the second sample (Swashbuckler 10 / Gunslinger 1) |
| `operator-2` | the first sample (Skald 8 / Shifter 1) |

The label is the sample's place in the sorted file list (`operator_samples.rs`); the second sample sorts first.
Check: `ls $HOME/workspace/outbox/codex/samples/*.pcg | LC_ALL=C sort | while IFS= read -r f; do grep -a '^CLASS:' "$f" | cut -d'|' -f1,2 | paste -sd' '; done`
prints `CLASS:Swashbuckler|LEVEL:10 CLASS:Gunslinger|LEVEL:1` then `CLASS:Skald|LEVEL:8 CLASS:Shifter|LEVEL:1`.

## 1. The runs

All on this host (`RUN_TESTS_GUESTS=`: each reads an operator sample), `CARGO_TARGET_DIR=$HOME/cargo-target/stc51-e0-3`.
`<scratch>` is a folder outside the repo. Exit codes and seconds are the door's result files
(`~/.local/state/codex-run-tests/results/*.json`, key `exit_code`, `seconds`).

| # | Command | Exit | Wall |
|---|---|---|---|
| 1 | `bash scripts/oracle_harness/pcg_import_parity/run.sh --operator` (fresh PCGen export, both samples, `.txt` and `.pdf`) | 0 | 11 m 13 s (`time`) |
| 2 | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo run --locked -q -p codex-ingest --bin pcg_import -- <sample.pcg> --out <scratch>/wire-operator-<n>.json`, once per sample (the converter's file, with its notes block) | 0, 0 | 658 s, 427 s (build included) |
| 3 | `PCG_PARITY_OUT=<scratch>/root-out RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity -- --nocapture` | 101 | 2523 s (test 1449.86 s) |
| 4 | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_operator_file -- --nocapture` | 0 | 144 s |
| 5 | `PCG_PARITY_OUT=<scratch>/desk-out RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml pcg_import_parity_desktop_operator_file -- --ignored --nocapture` | 101 | 735 s (test 697.16 s) |
| 6 | `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml import_operator_file -- --ignored --nocapture` | 0 | 564 s |
| 7 | run 5's test binary again, outside the door, with `TMPDIR=<scratch>/keep-tmp` and an `LD_PRELOAD` shim (in `<scratch>`) that makes `unlink`, `unlinkat` and `rmdir` do nothing, so each import's saved character folder stays for reading | 101 | test 735.18 s |

Run 7 is a measuring aid, not a gate: the gate deletes its scratch import, and the saved files (`skill` lines,
`custom.json`, `bio.json`) are read from it. It printed the same two lines as run 5:
`operator-1 (desktop): fields compared 310, equal 252, differences 58, ruled 0, open work rows 6, failing 58` and
`operator-2 (desktop): fields compared 448, equal 342, differences 106, ruled 0, open work rows 0, failing 106`.

The gates fail by design (E0.1): no row of either list is `ruled`. The card's test-first condition holds: the
desktop gate fails on the first sample's Armor Class, `operator-2	ac	26	29` in
`<scratch>/desk-out/operator-2.differences.tsv`.

Gate lines (run 3 and run 5):

```
operator-1: fields compared 205, equal 195, differences 10, ruled 0, open work rows 4, failing 10
operator-2: fields compared 171, equal 161, differences 10, ruled 0, open work rows 0, failing 10
28 failures:
operator-1 (desktop): fields compared 310, equal 252, differences 58, ruled 0, open work rows 6, failing 58
operator-2 (desktop): fields compared 448, equal 342, differences 106, ruled 0, open work rows 0, failing 106
186 failures:
```

Failures by kind, `sed -E 's/\t.*//; s/: operator-[0-9].*//; s/ListRow.*/ListRow/' <failure block> | sort | uniq -c`:
root 4 open work + 16 differences no list holds + 8 listed rows no longer measured = 28; desktop 6 open work +
52 + 106 differences no list holds + 22 listed rows no longer measured = 186. The committed builds: root
`62 of 62 builds compared, 0 differences`.

Run 4: `operator-1: EQUIPNAME lines 89, zero 1, held 88, stacks 90, pieces 217, stacked 217`;
`operator-2: EQUIPNAME lines 71, zero 0, held 71, stacks 71, pieces 115, stacked 113`. Run 6:
`operator-1 app: held rows 90, ... pieces wire 333 rows 333, custom names 23 shown 23` and
`operator-2 app: held rows 71, ... pieces wire 113 rows 113, custom names 46 shown 46`.

## 2. Totals, PCGen against Codex

PCGen: the fresh export (`grep -E '^(AC\.TOTAL|HP|STAT\.2\.SCORE|CHECK\.[012]\.TOTAL|pcg\.skillpoints\.unused)=' <export>.txt`).
Codex: the desktop import's engine rows (`awk -F'\t' '$1=="defense.baseline_armor_class" || $1=="hit_points.max" || $1 ~ /^defense\.total_save\./' <scratch>/desk-out/operator-<n>.rows.tsv`),
Constitution and the skill points left from the gate's Codex value (its `stat.CON` and `skillpoints.unused` rows;
where the gate prints no row the two are equal).

| | Armor Class | Hit points | Constitution | Fortitude | Reflex | Will | Skill points left |
|---|---|---|---|---|---|---|---|
| operator-1, PCGen | 24 | 126 | 18 | +9 | +15 | +3 | 0 |
| operator-1, Codex | 24 | 115 | 16 | +8 | +15 | +3 | 6 |
| operator-2, PCGen | 26 | 84 | 16 | +11 | +5 | +5 | 0 |
| operator-2, Codex | 29 | 84 | 16 | +11 | +5 | +5 | 5 |

## 3. Weapons: attack set and range increment

PCGen: `WEAPON.<n>.NAME`, `ATTACK.<k>`, `RANGE` of the export. Codex: the rows
`combat.weapon_iterative_attack.<line>.<k>`, `combat.weapon_range_increment.<line>` and the count of
`combat.weapon_range_band.<line>.<k>` (`awk -F'\t' '$1 ~ /^combat\.weapon_(attack_bonus|iterative_attack|range_increment|range_band)\./' <scratch>/desk-out/operator-<n>.rows.tsv`).
The record's range is the corpus record's `RANGE` token (`data/corpus/ultimate_combat/equipment/pistol_dragon.json`,
`rifle_pepperbox.json`; `data/corpus/core_rulebook/equipment/arms_armor/light_crossbow_base.json`, `dart_base.json`,
`dagger_base.json`; `data/corpus/core_rulebook/equipment/general/oil_1_pint_flask.json`). PCGen's export holds a
range per weapon line; the Codex increment is compared with the record (intake items 7 and 8).

| Sample | PCGen weapon | PCGen attacks | PCGen range | Codex line | Codex iterative rows | Codex increment / record | Band rows |
|---|---|---|---|---|---|---|---|
| operator-1 | the named longsword | +20/+15/+10 | 0 | longsword | 20/15/10 | 0 / melee | 0 |
| operator-1 | Darkwood Buckler | +11/+6/+1 | 0 | none (CODEX-485) | none | - | 0 |
| operator-1 | Rifle (Pepperbox) | +18/+13/+8 | 80 ft. | riflepepperbox | 14/9/4 (CODEX-486) | 80 / 80 | 5 |
| operator-1 | Cane Sword Pistol (Dragon) | +18/+13/+8 | 20 ft. | pistoldragon | 18/13/8 | 20 / 20 | 5 |
| operator-1 | (none) | | | unarmedstrike | 11/6/1 | - | 0 |
| operator-2 | Shifter Claw | +9/+9 | 0 | shifterclaw | none (two natural attacks, attack row 9) | - | 0 |
| operator-2 | +2/Disruption Heavy Mace (Small) | +7/+2 | 0 | heavymace | 11/6 (CODEX-489) | 0 / melee | 0 |
| operator-2 | +2/+2 Light Steel Shield (Small) | +3 | 0 | lightsteelshield | 11/6 (CODEX-489) | 0 / melee | 0 |
| operator-2 | Silver Coin Shot | +9/+4 | 20 ft. | dart (CODEX-493) | 9/4 | 20 / 20 | 5 |
| operator-2 | Masterwork Light Crossbow (Small) | +8/+3 | 80 ft. | lightcrossbow | 10/5 (CODEX-490) | 80 / 80 | 10 |
| operator-2 | Masterwork Short Sword (Small) | +10/+5 | 0 | shortsword | 10/5 | 0 / melee | 0 |
| operator-2 | Oil, 1 Pint Flask | +7/+2 | 10 ft. | oil1pintflask | 7/2 | 10 / 10 | 5 |
| operator-2 | Masterwork Silver Dagger (Small) | +10/+5 | 0 | daggersilvermasterwork | 10/5 | 0 / melee | 0 |
| operator-2 | Masterwork Silver Dagger (Small/Thrown) | +10/+5 | 10 ft. | daggersilvermasterworkthrown | 10/5 | 10 / 10 | 5 |
| operator-2 | (none) | | | unarmedstrike | 9/4 | - | 0 |

Every imported weapon copy with a Codex line has `combat.weapon_iterative_attack` rows, except the shifter claw
(natural attacks, not iterative); every ranged line has `combat.weapon_range_band` rows (5, or 10 for the crossbow,
a projectile weapon). The buckler copy has no line, so none. Every Codex increment equals its record's.

## 4. Languages

PCGen `pcg.languages` against the saved `bio.json` `languages` (run 7): equal on both, so the root gate prints no
`languages` row.

- operator-1: Catfolk, Common, Draconic, Drow Sign Language, Dwarven, Elven, Sylvan (7 of 7 equal).
- operator-2: Common, Druidic, Giant, Gnome, Sylvan (5 of 5 equal).

## 5. The import log's three lists

From the converter's file (run 2, `bio.notes`) and, for "Custom parts not applied", the saved `bio.json` (run 7);
the desktop adds that section at import (`character_hub.rs`, `import_pcg_json`).

operator-1, "Lines kept as custom feats" (17): `[NAME:Creature with Class Levels]`, `[NAME:REACH_5]`,
`[NAME:Human Ethnicity]`, `[NAME:Race Bonus Language ~ All]`, `[NAME:Human]`, `[NAME:Bonus Language ~ Any Spoken]`
(TEMPLATESAPPLIED, E1.2 (1)); `Swashbuckler` (the favored-class line, CODEX-494); `+1 Bonus Feat`,
`+1 CON Score Bonus`, `+1 Skill Rank`, `Add Language` (GM awards, E1.3); `Human Ethnicity ~ None`, `Region ~ None`,
`Add Swashbuckler Feat` (placeholders, E1.2 (4)); `Trait ~ Charming`, `Trait ~ World Traveler` (traits, E1.2 (2));
`Y` (CHRONICLEENTRY, CODEX-494). "Eqmods kept as text": none. "Custom parts not applied" (1):
`Gloves of Arrow Snaring: Special Ability ~ Uses per Day / 2` (CODEX-494). Also "Lines with 0 copies" (1):
`Battered Musket`.

operator-2, "Lines kept as custom feats" (22): 17 TEMPLATESAPPLIED lines (`Creature with Class Levels`, `REACH_5`,
six `Race Bonus Language ~ <language>`, `Masterpiece Activation`, two more activation templates, `Gnome`,
`Shifter Bonus Languages`, `Shifter Claw 2 (Small)`, `Gear Gnome`, `Shifter Claw 2 (Medium)`, a regional affinity;
E1.2 (1)); `Skald` (favored class, E1.2 (3)); `Gnome Knowledge Selection` (stays custom by E1.2's criterion);
the region line (E1.2 (4), its name withheld: the package holds the record only under a neutral name);
`Trait ~ Devotee of the Green`, `Trait ~ Trustworthy` (traits, E1.2 (2)). "Eqmods kept as text" (3):
`Celestial Armor (Small): EQMOD Special Ability ~ Enhancement Cost|13100` (E1.1),
`Masterwork Clockwork Parts: EQMOD _WEIGHTADD|19` and `Silver Coin Shot: EQMOD _WEIGHTADD|-0,23` (CODEX-494).
"Custom parts not applied" (1): `Disguise Kit: Special Ability ~ Charged Item / 10 Maximum` (E1.2 (5)).

Counts: `python3 -c "import json;n=json.load(open('<scratch>/wire-operator-<n>.json'))['bio']['notes'];print(n.count('kept as a custom feat'))"`
prints 17 and 22; the report's `outcome` counts (`collections.Counter(l['outcome'] for l in w['report']['lines'])`)
are operator-1 mapped 271, derived 75, setting 26, custom 17, added 1 (390 lines) and operator-2 mapped 240,
derived 84, setting 26, custom 22, added 1 (373 lines).

## 6. Saved skills, custom grants, available and spent

From the saved character of run 7: `awk -F: '/^skill=/{s+=$NF; c++} END{print c, s}' <root>/authoritative_character_input.txt`,
`custom.json` `grants`. Available = the gate's skill points left + spent (the gate computes left as
`skill_point_total` less the saved ranks).

| | Skill lines saved | Ranks spent | Custom grants | Available | Left (Codex) | Left (PCGen) |
|---|---|---|---|---|---|---|
| operator-1 | 28 | 61 | 1: `favored-class-skill-points-0`, skill_points +1 | 67 | 6 | 0 |
| operator-2 | 27 | 48 | 1: `favored-class-skill-points-0`, skill_points +8 | 53 | 5 | 0 |

Saved `skillAllocations` (skill, ranks):

- operator-1: acrobatics 5, bluff 6, climb 1, craft_alchemy 1, craft_traps 1, diplomacy 4, escape_artist 1,
  handle_animal 1, heal 1, intimidate 5, knowledge_engineering 3, knowledge_local 1, knowledge_nature 1,
  knowledge_nobility 1, linguistics 2, perception 11, perform_comedy 1, perform_oratory 1, perform_wind_instruments 1,
  profession_engineer 1, profession_stable_master 1, ride 1, sense_motive 4, sleight_of_hand 1, stealth 2, survival 1,
  swim 1, fly 1.
- operator-2: acrobatics 1, appraise 1, bluff 1, craft_clockwork 1, craft_cloth 2, craft_clothing 1, diplomacy 1,
  handle_animal 2, heal 1, intimidate 1, knowledge_nature 1, perception 9, perform_oratory 5, perform_sing 1, ride 1,
  spellcraft 5, stealth 1, survival 1, use_magic_device 4, knowledge_arcana 1, knowledge_engineering 1,
  knowledge_geography 1, knowledge_history 1, knowledge_planes 1, knowledge_religion 1, knowledge_local 1,
  knowledge_dungeoneering 1.

**The skill points left are the lost ranks of a second class (proven, by measurement).** A file skill line can hold
two `CLASSBOUGHT` entries; the saved rank is the first entry's only. File against saved, per skill (a script that sums
every `RANKS:` of each `SKILL:` line and compares it with the saved `skill=` lines):

- operator-1: Diplomacy file 10 (`CLASS:Swashbuckler|RANKS:4.0` + `CLASS:Gunslinger|RANKS:6.0`), saved 4: 6 lost;
  Fly file 0, saved 1 (the favored-class rank the importer adds). 66 - 6 + 1 = 61 spent; 67 - 61 = 6 left.
- operator-2: Craft (Cloth) file 5 (2 + 3), saved 2; Diplomacy file 3 (1 + 2), saved 1: 5 lost; eight Knowledge
  skills file 0, saved 1 each (the 8 favored-class ranks). 45 - 5 + 8 = 48 spent; 53 - 48 = 5 left.

The converter's own file already holds 61 and 48 (`sum(a['ranks'] for a in w['characterInput']['chosen']['skillAllocations'])`
on run 2's file), so the loss is in the converter, not in the save. This is E1.4's input; its criterion owns it.

## 7. Every open row, with its mark and the card that closes it

Open, per D-16 and Q-6: every difference both gates measure (no row is `ruled`, so each is open, whatever its
list mark), plus every row of the old lists the gates no longer measure as listed. The mark column is the old
list's mark for that field (`explained.tsv` root, `explained_desktop.tsv` desktop), or `unlisted`. A row with two
cards closes when both have landed.

Open rows per sample (`awk -F'\t' 'NR>1{n[$1]++} END{for(k in n) print k, n[k]}' <scratch>/open-rows.tsv`):

| Sample | Root measured | Desktop measured | Old rows not measured as listed | Open rows |
|---|---|---|---|---|
| operator-1 (the second sample) | 10 | 58 | 8 root + 22 desktop | **98** |
| operator-2 (the first sample) | 10 | 106 | 0 | **116** |

Rows per closing card (`awk -F'\t' 'NR>1{n=split($8,a,","); for(i=1;i<=n;i++) c[a[i]]++} END{for(k in c) print c[k], k}' <scratch>/open-rows.tsv`;
a row with two cards counts under each):

| Card | Rows | What closes |
|---|---|---|
| E1.1 (CODEX-444) | 4 | the first sample's Armor Class 29 against 26 |
| E1.2 (CODEX-445) | 10 | traits (the second sample's two, the first sample's two and their skills) |
| E1.3 (CODEX-446) | 13 | the GM awards: Constitution, hit points, Fortitude, Bluff and Knowledge (planes) ranks, Diplomacy's award rank |
| E1.4 (CODEX-447) | 8 | the skill points left; the ranks of a skill line's second class |
| CODEX-475 | 44 | class-skill +3 from the one-level class only |
| CODEX-476 | 16 | the first sample's armour check penalty -1 against -2 |
| CODEX-477 | 14 | the second sample's class features read absent |
| CODEX-478 | 20 | the first sample's Perform-substituted skill lines |
| CODEX-479 | 18 | the first sample's known spells' times-known |
| CODEX-480 | 10 | Not Carried lines (needs the operator's ruling) |
| CODEX-481 | 30 | old-list rows not measured as listed (needs the operator's ruling) |
| CODEX-482 | 1 | an equipment-set quantity (needs the operator's ruling) |
| CODEX-483 | 8 | Small weight 0.125 rounding |
| CODEX-484 | 2 | darkwood buckler weight |
| CODEX-485 | 9 | the buckler's weapon line |
| CODEX-486 | 3 | the pepperbox rifle's -4 |
| CODEX-487 | 1 | an item's spell DC |
| CODEX-488 | 3 | skill misc terms with no cause found |
| CODEX-489 | 3 | the mace and shield with no two-weapon penalty |
| CODEX-490 | 2 | the light crossbow +2 |
| CODEX-491 | 2 | the Small claw die |
| CODEX-492 | 2 | thrown lines' -1 damage |
| CODEX-493 | 1 | the coin shot imported as a dart |

No row is without a card: the classifier's `UNMAPPED` count is 0 (`grep -c UNMAPPED <scratch>/open-rows.tsv`).
Total open rows 98 + 116 = 214 (`awk 'END{print NR-1}' <scratch>/open-rows.tsv`).

#### operator-1

| # | gate | field | PCGen | Codex | mark | state | closed by |
|---|---|---|---|---|---|---|---|
| 1 | root | `gear.500gp_supplies_tailoring@notcarried` | absent | 1 | codex-rule | measured | CODEX-480 |
| 2 | root | `gear.500gp_supplies_tailoring@notcarried.weight` | absent | 1 | unlisted | measured | CODEX-480 |
| 3 | root | `gear.68_codex_equip_equipment_items_lst_magic_manifest_merchants_mmf_named_unit@notcarried` | absent | 1 | unlisted | measured | CODEX-480 |
| 4 | root | `gear.68_codex_equip_equipment_items_lst_magic_manifest_merchants_mmf_named_unit@notcarried.weight` | absent | 1 | unlisted | measured | CODEX-480 |
| 5 | root | `gear.buckler_darkwood@equipped.weight` | 2.5 | 1.25 | unlisted | measured | CODEX-484 |
| 6 | root | `gear.cracked_ioun_mulberry_pentacle_stone@equipped` | 2 | 1 | oracle-departs | measured | CODEX-482 |
| 7 | root | `gear.expensive_hat_heavy@notcarried` | absent | 1 | codex-rule | measured | CODEX-480 |
| 8 | root | `gear.expensive_hat_heavy@notcarried.weight` | absent | 2 | unlisted | measured | CODEX-480 |
| 9 | root | `gear.immovable_rod@notcarried` | absent | 1 | codex-rule | measured | CODEX-480 |
| 10 | root | `gear.immovable_rod@notcarried.weight` | absent | 5 | unlisted | measured | CODEX-480 |
| 11 | desktop | `ability.1conscorebonus2x` | held | absent | unlisted | measured | E1.3 (CODEX-446) |
| 12 | desktop | `ability.1skillrankbluffdiplomacyknowledgeplanes` | held | absent | unlisted | measured | E1.3 (CODEX-446) |
| 13 | desktop | `ability.addlanguagecatfolkdwarvensylvan` | held | absent | unlisted | measured | E1.3 (CODEX-446) |
| 14 | desktop | `ability.charming` | held | absent | unlisted | measured | E1.2 (CODEX-445) |
| 15 | desktop | `ability.derringdo` | held | absent | unlisted | measured | CODEX-477 |
| 16 | desktop | `ability.dodgingpanache` | held | absent | unlisted | measured | CODEX-477 |
| 17 | desktop | `ability.gritpanacheluck` | held | absent | unlisted | measured | CODEX-477 |
| 18 | desktop | `ability.gunslingerbatteredgunbatteredmusket` | held | absent | unlisted | measured | CODEX-477 |
| 19 | desktop | `ability.kipup` | held | absent | unlisted | measured | CODEX-477 |
| 20 | desktop | `ability.menacingswordplay` | held | absent | unlisted | measured | CODEX-477 |
| 21 | desktop | `ability.opportuneparryandriposte` | held | absent | unlisted | measured | CODEX-477 |
| 22 | desktop | `ability.precisestrike` | held | absent | unlisted | measured | CODEX-477 |
| 23 | desktop | `ability.precisestrikelight` | held | absent | unlisted | measured | CODEX-477 |
| 24 | desktop | `ability.precisestrikeonehanded` | held | absent | unlisted | measured | CODEX-477 |
| 25 | desktop | `ability.superiorfeint` | held | absent | unlisted | measured | CODEX-477 |
| 26 | desktop | `ability.swashbucklerinitiative` | held | absent | unlisted | measured | CODEX-477 |
| 27 | desktop | `ability.swashbucklersgrace` | held | absent | unlisted | measured | CODEX-477 |
| 28 | desktop | `ability.targetedstrike` | held | absent | unlisted | measured | CODEX-477 |
| 29 | desktop | `ability.worldtravelerdiplomacy` | held | absent | unlisted | measured | E1.2 (CODEX-445) |
| 30 | desktop | `carried.weight` | 56.5 | 55.25 | unlisted | measured | CODEX-484 |
| 31 | desktop | `hp` | 126 | 115 | fixable | measured | E1.3 (CODEX-446) |
| 32 | desktop | `save.fortitude` | 9 | 8 | fixable | measured | E1.3 (CODEX-446) |
| 33 | desktop | `save.fortitude.misc` | 4 | 3 | unlisted | measured | E1.3 (CODEX-446) |
| 34 | desktop | `skill.bluff.misc` | 5 | 6 | unlisted | measured | CODEX-488 |
| 35 | desktop | `skill.bluff.rank` | 7 | 6 | unlisted | measured | E1.3 (CODEX-446) |
| 36 | desktop | `skill.diplomacy` | 21 | 11 | fixable | measured | E1.4 (CODEX-447), E1.3 (CODEX-446), CODEX-475 |
| 37 | desktop | `skill.diplomacy.misc` | 6 | 3 | unlisted | measured | CODEX-475 |
| 38 | desktop | `skill.diplomacy.rank` | 11 | 4 | unlisted | measured | E1.4 (CODEX-447), E1.3 (CODEX-446) |
| 39 | desktop | `skill.escapeartist` | 9 | 6 | fixable | measured | CODEX-475 |
| 40 | desktop | `skill.escapeartist.misc` | 2 | -1 | unlisted | measured | CODEX-475 |
| 41 | desktop | `skill.knowledgenobility` | 5 | 2 | fixable | measured | CODEX-475 |
| 42 | desktop | `skill.knowledgenobility.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 43 | desktop | `skill.knowledgeplanes` | 2 | 1 | fixable | measured | E1.3 (CODEX-446) |
| 44 | desktop | `skill.knowledgeplanes.rank` | 1 | 0 | unlisted | measured | E1.3 (CODEX-446) |
| 45 | desktop | `skill.performcomedy` | 8 | 5 | codex-rule | measured | CODEX-475 |
| 46 | desktop | `skill.performcomedy.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 47 | desktop | `skill.performoratory` | 10 | 5 | codex-rule | measured | CODEX-475, CODEX-488 |
| 48 | desktop | `skill.performoratory.misc` | 5 | 0 | unlisted | measured | CODEX-475, CODEX-488 |
| 49 | desktop | `skill.performwindinstruments` | 8 | 5 | codex-rule | measured | CODEX-475 |
| 50 | desktop | `skill.performwindinstruments.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 51 | desktop | `skill.sensemotive` | 7 | 4 | fixable | measured | CODEX-475 |
| 52 | desktop | `skill.sensemotive.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 53 | desktop | `skillpoints.unused` | 0 | 6 | unlisted | measured | E1.4 (CODEX-447) |
| 54 | desktop | `spell.magicitem.0.touchofthesea.dc` | 10 | 11 | unlisted | measured | CODEX-487 |
| 55 | desktop | `stat.CON` | 18 | 16 | fixable | measured | E1.3 (CODEX-446) |
| 56 | desktop | `stat.CON.mod` | 4 | 3 | unlisted | measured | E1.3 (CODEX-446) |
| 57 | desktop | `weapon.buckler_darkwood.attack.0` | 11 | absent | unlisted | measured | CODEX-485 |
| 58 | desktop | `weapon.buckler_darkwood.attack.1` | 6 | absent | unlisted | measured | CODEX-485 |
| 59 | desktop | `weapon.buckler_darkwood.attack.2` | 1 | absent | unlisted | measured | CODEX-485 |
| 60 | desktop | `weapon.buckler_darkwood.basedamage` | 1d3 | absent | unlisted | measured | CODEX-485 |
| 61 | desktop | `weapon.buckler_darkwood.category` | Non-Standard-Melee | absent | unlisted | measured | CODEX-485 |
| 62 | desktop | `weapon.buckler_darkwood.crit` | 20 | absent | unlisted | measured | CODEX-485 |
| 63 | desktop | `weapon.buckler_darkwood.damage` | 1d3 | absent | unlisted | measured | CODEX-485 |
| 64 | desktop | `weapon.buckler_darkwood.mult` | 2 | absent | unlisted | measured | CODEX-485 |
| 65 | desktop | `weapon.buckler_darkwood.range` | 0 | absent | unlisted | measured | CODEX-485 |
| 66 | desktop | `weapon.pepperbox_rifle.attack.0` | 18 | 14 | unlisted | measured | CODEX-486 |
| 67 | desktop | `weapon.pepperbox_rifle.attack.1` | 13 | 9 | unlisted | measured | CODEX-486 |
| 68 | desktop | `weapon.pepperbox_rifle.attack.2` | 8 | 4 | unlisted | measured | CODEX-486 |
| 69 | root | `*` | * | not-computed | desktop-computes | old row, not measured as listed | CODEX-481 |
| 70 | root | `feat.gunsmithing` | held | absent | fixable | old row, not measured as listed | CODEX-481 |
| 71 | root | `feat.improvedcritical` | held | absent | fixable | old row, not measured as listed | CODEX-481 |
| 72 | root | `gear.cloak_harborwing@notcarried` | absent | 1 | codex-rule | old row, not measured as listed | CODEX-481 |
| 73 | root | `spell.expeditiousretreat` | held | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 74 | root | `spell.touchofthesea` | held | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 75 | root | `stat.CON` | 18 | 14 | desktop-computes | old row, not measured as listed | CODEX-481 |
| 76 | root | `stat.DEX` | 22 | 20 | desktop-computes | old row, not measured as listed | CODEX-481 |
| 77 | desktop | `ac` | 24 | 19 | fixable | old row, not measured as listed | CODEX-481 |
| 78 | desktop | `attack.melee` | 11 | 12 | codex-rule | old row, not measured as listed | CODEX-481 |
| 79 | desktop | `attack.ranged` | 18 | 17 | fixable | old row, not measured as listed | CODEX-481 |
| 80 | desktop | `skill.acrobatics` | 13 | 14 | fixable | old row, not measured as listed | CODEX-481 |
| 81 | desktop | `skill.bluff` | 16 | 15 | fixable | old row, not measured as listed | CODEX-481 |
| 82 | desktop | `skill.craftalchemy` | 5 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 83 | desktop | `skill.crafttraps` | 5 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 84 | desktop | `skill.diplomacy` | 21 | 10 | fixable | old row, not measured as listed | CODEX-481 |
| 85 | desktop | `skill.escapeartist` | 9 | 7 | fixable | old row, not measured as listed | CODEX-481 |
| 86 | desktop | `skill.perception` | 17 | 14 | fixable | old row, not measured as listed | CODEX-481 |
| 87 | desktop | `skill.performcomedy` | 8 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 88 | desktop | `skill.performoratory` | 10 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 89 | desktop | `skill.performwindinstruments` | 8 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 90 | desktop | `skill.professionengineer` | 4 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 91 | desktop | `skill.professionstablemaster` | 4 | absent | codex-rule | old row, not measured as listed | CODEX-481 |
| 92 | desktop | `skill.ride` | 9 | 10 | fixable | old row, not measured as listed | CODEX-481 |
| 93 | desktop | `skill.sleightofhand` | 9 | 10 | fixable | old row, not measured as listed | CODEX-481 |
| 94 | desktop | `skill.stealth` | 7 | 8 | fixable | old row, not measured as listed | CODEX-481 |
| 95 | desktop | `weapon.pepperbox_rifle.attack` | 18 | 13 | fixable | old row, not measured as listed | CODEX-481 |
| 96 | desktop | `skill.climb` | 5 | 6 | fixable | old row, not measured as listed | CODEX-481 |
| 97 | desktop | `skill.swim` | 5 | 6 | fixable | old row, not measured as listed | CODEX-481 |
| 98 | desktop | `skill.fly` | 6 | 7 | fixable | old row, not measured as listed | CODEX-481 |

#### operator-2

| # | gate | field | PCGen | Codex | mark | state | closed by |
|---|---|---|---|---|---|---|---|
| 1 | root | `gear.2_chainmail_small@notcarried` | absent | 1 | unlisted | measured | CODEX-480 |
| 2 | root | `gear.2_chainmail_small@notcarried.weight` | absent | 20 | unlisted | measured | CODEX-480 |
| 3 | root | `gear.artisan_clothing_s_tools@bag_holding_ii_of_type.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 4 | root | `gear.belt_pouch_small@bag_holding_ii_of_type.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 5 | root | `gear.belt_pouch_small@equipped.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 6 | root | `gear.birds_cap_nest@backpack_masterwork_small.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 7 | root | `gear.camping@bag_holding_ii_of_type.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 8 | root | `gear.cap_scally@backpack_masterwork_small.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 9 | root | `gear.food_stuffs@bag_holding_ii_of_type.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 10 | root | `gear.weapons@bag_holding_ii_of_type.weight` | 0.12 | 0.13 | unlisted | measured | CODEX-483 |
| 11 | desktop | `ability.devoteeofthegreenknowledgenature` | held | absent | unlisted | measured | E1.2 (CODEX-445) |
| 12 | desktop | `ability.trustworthy` | held | absent | unlisted | measured | E1.2 (CODEX-445) |
| 13 | desktop | `ac` | 26 | 29 | unlisted | measured | E1.1 (CODEX-444) |
| 14 | desktop | `ac.armor` | 9 | 12 | unlisted | measured | E1.1 (CODEX-444) |
| 15 | desktop | `ac.flatfooted` | 25 | 28 | unlisted | measured | E1.1 (CODEX-444) |
| 16 | desktop | `armor.armor_celestial.accheck` | -2 | -1 | unlisted | measured | CODEX-476 |
| 17 | desktop | `armor.armor_celestial.totalac` | 9 | 12 | unlisted | measured | E1.1 (CODEX-444) |
| 18 | desktop | `armor_check` | -2 | -1 | unlisted | measured | CODEX-476 |
| 19 | desktop | `skill.acrobatics` | 3 | 4 | unlisted | measured | CODEX-476 |
| 20 | desktop | `skill.acrobatics.misc` | 1 | 2 | unlisted | measured | CODEX-476 |
| 21 | desktop | `skill.appraise` | 5 | 2 | unlisted | measured | CODEX-475 |
| 22 | desktop | `skill.appraise.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 23 | desktop | `skill.bluff` | 9 | 6 | unlisted | measured | CODEX-475 |
| 24 | desktop | `skill.bluff.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 25 | desktop | `skill.bluffperformsing` | 9 | absent | unlisted | measured | CODEX-478 |
| 26 | desktop | `skill.bluffperformsing.abmod` | 5 | absent | unlisted | measured | CODEX-478 |
| 27 | desktop | `skill.bluffperformsing.acheck` | NONE | absent | unlisted | measured | CODEX-478 |
| 28 | desktop | `skill.bluffperformsing.misc` | 3 | absent | unlisted | measured | CODEX-478 |
| 29 | desktop | `skill.bluffperformsing.rank` | 1 | absent | unlisted | measured | CODEX-478 |
| 30 | desktop | `skill.climb` | -1 | 0 | unlisted | measured | CODEX-476 |
| 31 | desktop | `skill.climb.misc` | -2 | -1 | unlisted | measured | CODEX-476 |
| 32 | desktop | `skill.craftcloth` | 9 | 6 | unlisted | measured | E1.4 (CODEX-447) |
| 33 | desktop | `skill.craftcloth.rank` | 5 | 2 | unlisted | measured | E1.4 (CODEX-447) |
| 34 | desktop | `skill.diplomacy` | 12 | 6 | unlisted | measured | E1.4 (CODEX-447), CODEX-475, E1.2 (CODEX-445) |
| 35 | desktop | `skill.diplomacy.misc` | 4 | 0 | unlisted | measured | CODEX-475, E1.2 (CODEX-445) |
| 36 | desktop | `skill.diplomacy.rank` | 3 | 1 | unlisted | measured | E1.4 (CODEX-447) |
| 37 | desktop | `skill.diplomacyperformoratory` | 13 | absent | unlisted | measured | CODEX-478 |
| 38 | desktop | `skill.diplomacyperformoratory.abmod` | 5 | absent | unlisted | measured | CODEX-478 |
| 39 | desktop | `skill.diplomacyperformoratory.acheck` | NONE | absent | unlisted | measured | CODEX-478 |
| 40 | desktop | `skill.diplomacyperformoratory.misc` | 3 | absent | unlisted | measured | CODEX-478 |
| 41 | desktop | `skill.diplomacyperformoratory.rank` | 5 | absent | unlisted | measured | CODEX-478 |
| 42 | desktop | `skill.escapeartist` | -1 | 0 | unlisted | measured | CODEX-476 |
| 43 | desktop | `skill.escapeartist.misc` | -2 | -1 | unlisted | measured | CODEX-476 |
| 44 | desktop | `skill.fly` | 1 | 2 | unlisted | measured | CODEX-476 |
| 45 | desktop | `skill.fly.misc` | 0 | 1 | unlisted | measured | CODEX-476 |
| 46 | desktop | `skill.knowledgearcana` | 9 | 6 | unlisted | measured | CODEX-475 |
| 47 | desktop | `skill.knowledgearcana.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 48 | desktop | `skill.knowledgedungeoneering` | 9 | 6 | unlisted | measured | CODEX-475 |
| 49 | desktop | `skill.knowledgedungeoneering.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 50 | desktop | `skill.knowledgeengineering` | 9 | 6 | unlisted | measured | CODEX-475 |
| 51 | desktop | `skill.knowledgeengineering.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 52 | desktop | `skill.knowledgegeography` | 10 | 6 | unlisted | measured | CODEX-475, E1.2 (CODEX-445) |
| 53 | desktop | `skill.knowledgegeography.misc` | 8 | 4 | unlisted | measured | CODEX-475, E1.2 (CODEX-445) |
| 54 | desktop | `skill.knowledgehistory` | 9 | 6 | unlisted | measured | CODEX-475 |
| 55 | desktop | `skill.knowledgehistory.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 56 | desktop | `skill.knowledgelocal` | 9 | 6 | unlisted | measured | CODEX-475 |
| 57 | desktop | `skill.knowledgelocal.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 58 | desktop | `skill.knowledgenature` | 10 | 9 | unlisted | measured | E1.2 (CODEX-445) |
| 59 | desktop | `skill.knowledgenature.misc` | 8 | 7 | unlisted | measured | E1.2 (CODEX-445) |
| 60 | desktop | `skill.knowledgeplanes` | 9 | 6 | unlisted | measured | CODEX-475 |
| 61 | desktop | `skill.knowledgeplanes.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 62 | desktop | `skill.knowledgereligion` | 9 | 6 | unlisted | measured | CODEX-475 |
| 63 | desktop | `skill.knowledgereligion.misc` | 7 | 4 | unlisted | measured | CODEX-475 |
| 64 | desktop | `skill.performoratory` | 13 | 10 | unlisted | measured | CODEX-475 |
| 65 | desktop | `skill.performoratory.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 66 | desktop | `skill.performsing` | 9 | 6 | unlisted | measured | CODEX-475 |
| 67 | desktop | `skill.performsing.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 68 | desktop | `skill.ride` | 3 | 4 | unlisted | measured | CODEX-476 |
| 69 | desktop | `skill.ride.misc` | 1 | 2 | unlisted | measured | CODEX-476 |
| 70 | desktop | `skill.sensemotiveperformoratory` | 13 | absent | unlisted | measured | CODEX-478 |
| 71 | desktop | `skill.sensemotiveperformoratory.abmod` | 5 | absent | unlisted | measured | CODEX-478 |
| 72 | desktop | `skill.sensemotiveperformoratory.acheck` | NONE | absent | unlisted | measured | CODEX-478 |
| 73 | desktop | `skill.sensemotiveperformoratory.misc` | 3 | absent | unlisted | measured | CODEX-478 |
| 74 | desktop | `skill.sensemotiveperformoratory.rank` | 5 | absent | unlisted | measured | CODEX-478 |
| 75 | desktop | `skill.sensemotiveperformsing` | 9 | absent | unlisted | measured | CODEX-478 |
| 76 | desktop | `skill.sensemotiveperformsing.abmod` | 5 | absent | unlisted | measured | CODEX-478 |
| 77 | desktop | `skill.sensemotiveperformsing.acheck` | NONE | absent | unlisted | measured | CODEX-478 |
| 78 | desktop | `skill.sensemotiveperformsing.misc` | 3 | absent | unlisted | measured | CODEX-478 |
| 79 | desktop | `skill.sensemotiveperformsing.rank` | 1 | absent | unlisted | measured | CODEX-478 |
| 80 | desktop | `skill.spellcraft` | 9 | 6 | unlisted | measured | CODEX-475 |
| 81 | desktop | `skill.spellcraft.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 82 | desktop | `skill.stealth` | 7 | 8 | unlisted | measured | CODEX-476 |
| 83 | desktop | `skill.stealth.misc` | 5 | 6 | unlisted | measured | CODEX-476 |
| 84 | desktop | `skill.swim` | -1 | 0 | unlisted | measured | CODEX-476 |
| 85 | desktop | `skill.swim.misc` | -2 | -1 | unlisted | measured | CODEX-476 |
| 86 | desktop | `skill.usemagicdevice` | 12 | 9 | unlisted | measured | CODEX-475 |
| 87 | desktop | `skill.usemagicdevice.misc` | 3 | 0 | unlisted | measured | CODEX-475 |
| 88 | desktop | `skillpoints.unused` | 0 | 5 | unlisted | measured | E1.4 (CODEX-447) |
| 89 | desktop | `spell.knownspells.0.detectmagic.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 90 | desktop | `spell.knownspells.0.magehand.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 91 | desktop | `spell.knownspells.0.mending.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 92 | desktop | `spell.knownspells.0.message.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 93 | desktop | `spell.knownspells.0.spark.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 94 | desktop | `spell.knownspells.0.unwittingally.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 95 | desktop | `spell.knownspells.1.chordofshards.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 96 | desktop | `spell.knownspells.1.compelhostility.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 97 | desktop | `spell.knownspells.1.curelightwounds.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 98 | desktop | `spell.knownspells.1.hideouslaughter.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 99 | desktop | `spell.knownspells.1.tapinnerbeauty.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 100 | desktop | `spell.knownspells.2.allegro.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 101 | desktop | `spell.knownspells.2.blisteringinvective.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 102 | desktop | `spell.knownspells.2.honeyedtongue.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 103 | desktop | `spell.knownspells.2.masterworktransformation.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 104 | desktop | `spell.knownspells.3.confusion.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 105 | desktop | `spell.knownspells.3.goodhope.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 106 | desktop | `spell.knownspells.3.haste.times` | 1 | absent | unlisted | measured | CODEX-479 |
| 107 | desktop | `weapon.1_oil_pint.damage` | 1d6-1 | 1d6 | unlisted | measured | CODEX-492 |
| 108 | desktop | `weapon.claw_natural_primary_shifter.basedamage` | 1d4 | 1d3 | unlisted | measured | CODEX-491 |
| 109 | desktop | `weapon.claw_natural_primary_shifter.damage` | 1d4+1 | 1d3+1 | unlisted | measured | CODEX-491 |
| 110 | desktop | `weapon.coin_shot_silver.damage` | 1d6+3 | absent | unlisted | measured | CODEX-493 |
| 111 | desktop | `weapon.crossbow_light.attack.0` | 8 | 10 | unlisted | measured | CODEX-490 |
| 112 | desktop | `weapon.crossbow_light.attack.1` | 3 | 5 | unlisted | measured | CODEX-490 |
| 113 | desktop | `weapon.dagger_silver_thrown.damage` | 1d3-1 | 1d3 | unlisted | measured | CODEX-492 |
| 114 | desktop | `weapon.disruption_heavy_mace.attack.0` | 7 | 11 | unlisted | measured | CODEX-489 |
| 115 | desktop | `weapon.disruption_heavy_mace.attack.1` | 2 | 6 | unlisted | measured | CODEX-489 |
| 116 | desktop | `weapon.light_shield_steel.attack.0` | 3 | 11 | unlisted | measured | CODEX-489 |

## 8. Does not cover

- A field neither gate compares (for example CMB, initiative, spell slots per day): no row means not compared, not
  equal.
- The second sample's PCGen export is not stable from run to run (CODEX-472); the figures here are from one export,
  made at 00:57 (second sample) and 01:02 (first sample) on 2026-12-28 (`ls -la --time-style=full-iso <parity>/*.txt`).
- The screen and the print: these are engine rows and gate values, not what a tab shows.
- Causes marked guess or likely in the found cards are not traced; each card's first step names the row to read.
- The import of a sample on the packaged app (the sidecar): the converter here is the dev build of the same code.
