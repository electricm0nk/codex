# STC-47 batch 3: triage of full run 3 and its close-out

Branch `stc47/batch1`, head `04700a151b` (the close-out's re-pin commit). No code was changed and nothing was re-pinned.
No cargo was run. `git status --porcelain` was empty before and after. Every verdict comes from the logs, the dumps,
the table, and reading the code. Read-only Python checks wrote only to the scratchpad. Two retro corrections went to
`batch3/retro/stc47-triage-3.jsonl`.

Shorthand (run from the `stc47-batch1` tree root):

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
M=docs/stc/stc-47-pcgen-import/artifacts/batch_3/after-run-3-mechanism-counts.tsv
H=/home/ubuntu/cargo-target/stc47-handoff/batch3
FAILED() { awk '/^     Running /{r=$2} /^test .* \.\.\. FAILED$/{print r"\t"$2}' "$@"; }
eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet | grep ^export)"   # OK at 7f818006e3
```

## 0. Headline

| Figure | Value | Command |
|---|---|---|
| Stages green at `04700a151b` | **48 of 53. Not green.** root-lib, root-full, ingest-full, desktop and slow fail | `grep -E '^    (PASS\|FAIL)' $H/closeout/rerun-{four,slow}.log`; 48 is from run 3 at `55dfd37f74` |
| Failed test lines at the head | 8 lines, 7 distinct tests (root-lib's ring line repeats in root-full) | `FAILED $H/closeout/logs-four/*.log $H/closeout/logs-slow/slow.log` |
| Failed lines not reached | 2 (`market_price_census`). The desktop stage has no `--no-fail-fast` | `grep -n 'stage_start "desktop' -A2 scripts/verify.sh` (line 2023) |
| Verdicts | 1 test defect (engine right), 6 product defects in 7 lines, 1 pin blocked by D2, 1 verify.sh defect | section 1 |
| Difference rows | 1217 -> 686 (-531) | `awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' $M` |
| Table check | `686 rows, 37 mechanisms, 17 cards: OK` | `python3 scripts/oracle_harness/check_difference_table.py $D --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md --counts` |
| Ruled ledger rows | 157 (import 12, sheet 145). 0 lack a rule citation. The G1 ruled-row clause prints 0 | section 2.3 |
| Board | 18 of 58 complete on this branch. `tranche-47` has 59 cards: E7.6 is not on this branch | `awk -F'\|' '$2~/[A-Z]/&&$2!~/ID/{gsub(/ /,"",$5);s[$5]++} END{for(k in s)print k,s[k]}' docs/stc/stc-47-pcgen-import/kanban.md` |
| Cards the lead may set complete now | **none** | the suite is not green (§7.11) |

Corrections to the close-out and the integration report:

- **The ring of wizardry failure is a test defect. The engine is right.** The test's `rows(input)` already applies the
  real `ring_of_wizardry_i` record. That record carries `SpellCastMultiplier Arcane|1|2` since regeneration
  `5ad16d6c2b`. Then `with_ring_terms` adds the hand-made package's 6 a second time: 13 + 6 = 19. P4 (`35159d64ee`)
  was written on a base without that regeneration, and the merge joined the two.
  Proof: `grep -o 'SpellCastMultiplier[^}]*' data/sheet_rules/core_rulebook/equipment/ring_of_wizardry_i.json`;
  production applies it at `src/rules_core/pilot_compute/spellcasting.rs:808-810`, the test again at `:1117-1118`;
  `git merge-base --is-ancestor 5ad16d6c2b 35159d64ee` is false.
- **"The desktop stage stopped early" is the stage's own command.** `scripts/verify.sh:2023` runs
  `cargo_suite ... desktop --locked -j` with no `--no-fail-fast`. The header (`:16`) says that flag is mandatory. Any
  bin failure skips the 6 integration suites, so `market_price_census` has been hidden in three runs.
- **Two acceptance checks outside the suite are red** (section 3): `test_equipment_name_census.py` (a pin the newest
  books moved) and `book_onboarding_check.py` for the two newest books.

## 1. Every failed test at the close-out head

| # | Test (suite) | Verdict | Cause | Owner file | Size |
|---|---|---|---|---|---|
| 1 | `spellcasting::casting_block_tests::a_worn_ring_of_wizardry_doubles_the_base_slots_of_its_level` (root-lib and root-full, `unittests`) | **defect in the test** (engine right, not a pin) | 19 vs 13. The real ring and the test ring both apply (section 0). Fix: give the hand-made ring an item id the real package does not hold, or drop `with_ring_terms` and read `rows(worn)`. Keep the carried-ring assert | `src/rules_core/pilot_compute/spellcasting.rs` (tests) | XS |
| 2 | `multiclass_sheet_line_details::unchained_monk_flurry_in_a_mix_reads_the_total_base_attack_bonus` (`tests/class_levels`) | **defect** (D4) | 2 attacks, 3 expected at total BAB 6. `LINES_READING_CHARACTER_BAB` lists only the core monk line; the unchained line is a count and must be recomputed with `flurry_attack_count(total_bab)` | `src/rules_core/pilot_compute/multiclass_fold.rs` + `class_monk.rs` | S |
| 3 | `rules_core_equipment_record_via_converter::every_live_corpus_equipment_record_...` (ingest-full) | **defect** (twin) | Bracers of Archery (Greater) reads tohit 12 / damage 2, and (Lesser) reads tohit 10, on the converter side; the token read gives None. The record's chains 0 and 1 are untyped `WEAPONPROF=<bow>\|TOHIT` gated by `!PREWEAPONPROF` (the "as if proficient" offset). `weapon_enhancement_of` skips only typed non-Enhancement chains, so it sums these. Neither is an enhancement. Fix: skip a chain gated on `!PREWEAPONPROF` | `crates/codex-ingest/src/pcgen_import/ir_converter.rs:1299` `weapon_enhancement_of` | S |
| 4 | `corpus_ingest_diagnostic::tests::every_book_landed_in_rules_tables_is_reported` (desktop bin) | **defect** (E4.11) | `adventurers_armory_2` and `melee_tactics_toolbox` are landed but have no `book_status(..)` row | `apps/desktop/src-tauri/src/corpus_ingest_diagnostic.rs` | S |
| 5 | `sf_sheet_print::tests::sf_seed_printed_features_equal_the_features_the_converted_records_grant` (desktop bin) | **defect** (D2, open since batch 1) | `core:ability:skill_expertise` is printed (25) but not granted (24) | converter grant, or `apps/desktop/src-tauri/src/sf_sheet_print.rs:415`'s grant source | S-M |
| 6 | `sf_adapter::tests::the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` (desktop bin) | **moved pin, blocked by D2** | `SF-Envoy-3.json` is stale. Writing it now would pin D2 | `SF_SHEET_FIXTURES_WRITE=1` after #5 | XS |
| 7 | `feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted` (slow, root `unittests`) | **defect** (as the close-out found) | (43,39,2,0,2) vs (43,40,2,0,1). `aquatic_combatant` now resolves to the `melee_tactics_toolbox` record (value `Text`, no grants), not `ultimate_wilderness` (value `Number`), so +2 Swim is lost. Checked: `ls data/sheet_rules/*/feat/aquatic_combatant.json` gives both | `data/sheet_rules/melee_tactics_toolbox/feat/aquatic_combatant.json` (converter) or the same-slug order in `SheetRulePackage::find` | S |
| 8 | `market_price_census::{market_prices_are_positive_or_listed, market_price_census}` (desktop integration suite; not reached at the head; red in run 3's separate run, `integ3/desktop-suites.log`) | **defect** (repin-3 P1) | 18 Adventurer's Armory 2 rows have price 0. 16 kits state "Price N gp" in their text | converter price read (`crates/codex-ingest/src/lst_parser/equipment.rs`, `data/corpus/adventurers_armory_2/**`, needs a write grant) or a lead ruling | M |
| 9 | stage `desktop` itself | **defect in the instrument** | no `--no-fail-fast` (section 0) | `scripts/verify.sh:2023` (`gate` token) | XS |

Counts: 7 distinct failing tests at the head + 2 not reached. Test defect 1, product defects 6 (#2, #3, #4, #5, #7,
#8; #8 is 2 lines), blocked pin 1, instrument 1. No moved pin is left to apply except #6.
The close-out's 14 re-pins were not re-audited one by one. Their stage reruns are green for each named test.

## 2. The difference table after run 3

### 2.1 By bucket (`$M`; each line: `awk -F'\t' '!/^#/&&!/^mechanism/&&(<cond>){n++;b+=$2;a+=$3} END{print n,b,a}' $M`)

| Bucket | Condition | Mechanisms | Rows run 2 -> run 3 |
|---|---|---|---|
| Closed | `$2>0&&$3==0` | 9 | 133 -> 0 |
| Partly closed | `$3>0&&$3<$2` | 23 | 1014 -> 547 |
| Unchanged | `$2>0&&$3==$2` | 10 | 59 -> 59 |
| Grew | `$2>0&&$3>$2` | 3 | 11 -> 21 |
| New | `$2==0` | 1 | 0 -> 59 |

**One "closure" is a relabel.** `drone-file-refused` 61 -> 0 and `drone-values-not-on-the-import` 0 -> 59 are the
same file's rows, renamed by `classify.py` edit (b) once the file imports. Real closure in the closed bucket is
133 - 61 = 72 rows (weapon-line-parts 23, combat-maneuver-totals 13, dragon-disciple 9, armour-class-misc 8,
special-ability-row-not-read 7, AC-total-unattributed 6, class-granted-proficiency-feats 5, psionic-body 1).
Fully cut by real engine work: 1217 - 686 = 531 rows, of which 2 are a net relabel (61 -> 59).

### 2.2 Why the rest is open (sample rows and the dump)

Row shape: `awk -F'\t' -v m=<mech> '$5==m{x=$2; gsub(/[a-z0-9_@#]+\./,"*.",x); print $1,x,($3=="absent"?"pcA":"pc"),($4=="absent"?"cxA":"cx")}' $D | sort | uniq -c`.

| Mechanism (run 2 -> 3) | Card | What is left | Owner file, size |
|---|---|---|---|
| creature-race-not-on-the-sheet 198 -> 111 | E4.13l1 | all pf_goldielocks: spell 42 (34 are `.times` cx-absent), weapon 30 (natural attack lines absent), ability 19, skill 6, ac 4, load 3, attack 2, sr/dr/move 1 each (`awk -F'\t' '$5=="creature-race-not-on-the-sheet"{x=$2;sub(/\..*/,"",x);print x}' $D \| sort \| uniq -c`). Steps 5-10 of unowned-3 §A (size, natural attacks, fly, SR, DR, senses, spell times) | P8 chain; HD band in `convert.rs`; corpus grant for the dragon records. **L** (long pole). No ruled row allowed |
| drone-values-not-on-the-import 0 -> 59 (new, relabel) | E4.13l2 | every value cx-absent: skill ranks 11, stamina, resolve, KAC, level, money... The import attaches the drone but emits none of its numbers | `crates/codex-ingest/src/pcg_import/**` + the drone print path, or the comparison reads the drone block from the master. **L**. No ruled row allowed |
| gear-weight-not-read 61 -> 56 | E4.13e | 32 value rows on 29 builds (darkwood buckler 2.5 vs 5, Celestial Armor 20 vs 40, winged boots 2 vs 1, dueling gloves 0 vs 0.01); 23 SF gear cx-absent (sf_mechanic, sf_soldier); 1 pc-absent | `.COPY=` EQMOD loss and UE `.MOD` weights (lst parser + `data/corpus`, grant); SF bulk reader in `pcg_import_parity.rs`. **M** |
| special-ability-no-engine-row 56 -> 53 | E4.13g | energy resistances 11 (cold, fire, electricity), skilled 4, trapfinding 2, standardrage 2, ... | converter grant edges for resistances; reader names. **S-M** |
| weapon-attack-total 50 -> 43 | E4.13f | `.attack.N` value rows on 16+ builds: Falcon's Aim ranged +1, armour nonproficiency on attacks (kineticist, marksman), bow competence, two-weapon iteratives (unowned-3 §K) | `pilot_compute_corpus.rs`, `feat_pillar_and_pool_aggregation.rs` weapon lines; reader iteratives. **M** |
| per-spell-numbers-no-engine-row 92 -> 41 | E4.13h | `times`/`casterlevel`/`timeunit` of class spell-like abilities (antipaladin, inquisitor, medium, paladin), cx-absent | class-feature `SPELLS` as `#spell` lines (convert.rs + a regeneration) and `spell_use.rs` rows. **M** |
| item-spell-numbers 113 -> 35 | E4.13p | 23 `dc` rows on 16 builds, plus times/timeunit/casterlevel on 4 | `spell_use.rs`: an item spell's DC row. **S-M** |
| weapon-with-no-codex-row 54 -> 31 | E4.13o | splash attack/damage (acid, oil 1d6-4 vs 1d6), `stake_wood#2` / alchemical morningstar copies absent | `damage_total.rs` copy lines; Strength on splash is a D-41 candidate. **M** |
| skill-parts-no-engine-row 51 -> 26 | E4.13b | 17 `misc` value rows (bracers, ACP, shadow armour), bard/skald knowledge parts absent 8 | `equipment_effects.rs` worn EQMOD bonuses (unowned-3 §D); Knowledge parts reader. **S-M** |
| load-and-carried-weight 36 -> 32 | E4.13e | 31 `carried.weight` rows follow the gear weights; 1 oracle load | closes with gear weights. **S** after them |
| total-parts-no-engine-row 26 -> 22 | E4.13c | all `attack.ranged.misc` 1 vs 0: Falcon's Aim | worn-item ranged bonus on the ranged baseline. **S** |
| baseline-attack-figure 23 -> 22 | E4.13n1 | all `attack.ranged` 1 lower: the same bracers | same fix as above. **S** |
| thrown-weapon-line 24 -> 17 | E4.13 | pf_Paladin/pf_Rogue second copies `#2` absent (15) and `stake_thrown_wood.damage` (2, see 2.3) | copies per EQUIPSET entry (lead choice, unowned-3 J). **M** |
| casting-total-unattributed 19 -> 13 | E4.13 | arcanist/wizard per_day 7, hunter/vitalist known 6 | `class_casting_tables.rs` KNOWNSPELLS engine side; D-43 wizard universalist. **M** |
| starfinder-ability-names 15 -> 5 | E4.13m | sf_mechanic class features (wireless hack, exocortex mods, ...) absent | SF class-feature import. **S-M** |
| weapon-damage-ability 32 -> 5 | E4.13o | composite bow rating (hunter, marksman), shuriken (ninja), spiked gauntlet (shifter), stake | S each; shuriken row is a ruling gap (2.3) |
| class-spell-not-imported 22 -> 2 | E4.13h | goldielocks Heal (creature chain), psion Detect Psionics (KNOWNSPELLS) | **S** |
| feat-target-not-resolved 74 -> 4 | E4.13g | gunslinger pistol, sf_mechanic engineering, shifter bite, psion adapt body | `pcg_import` choosers. **S** each |
| armour-and-shield-lines 10 -> 5 | E4.13d | max_dex 3, armor_check 2 (drizzt, gunslinger mithral; fighter) | mithral one category lighter. **S-M** |
| worn-item-skill-bonus 26 -> 3; class-granted-bonus-feats 8 -> 3; armour-or-shield-bonus 6 -> 3; casting-no-engine-row 4 -> 2; class-speed-bonus 14 -> 13 | E4.13j, g, d, h, k | Perception +3 (2), Disable Device masterwork (1); 2 keen crit rows + Brew Potion; warpriest shield; oracle per_day, wizard known; walk speed (fast movement, mithral) | S each; class speed is `character_hub.rs` `land_speed_row`, M |
| Unchanged (10 mechanisms, 59 rows): armour-check-penalty 14, weapon-row-names-the-base-weapon 16, second-copy-of-a-weapon 13, feat-only 5, feat-target-only 3, natural-armour 3, SF bulk 2, armour-or-load-slows 1, item-granted-skill-ranks 1, psionic-manifesting 1 | d, f, o, g, g, j, m, d, j, q | named in unowned-3 (J: TEMPBONUS Power Attack line 8, mount-stowed rapier 8; mithral ACP; default-seeded feats and targets; vitalist level-0 DC is a D-41 candidate) | S-M each; J needs a lead choice |
| Grew: natural-attack-as-a-gear-line 3 -> 9, armour-class-dexterity-part 4 -> 6, spell-only-codex-holds 4 -> 6 | E4.13, j, h | goldielocks natural attacks now named (+ the misnamed pf_Rogue amulet of natural armour); drizzt/gunslinger max-Dex cap; default-seeded spells (light, cure light wounds) | S each |

50 rows are new by (character, value, pcgen, codex) since run 2 (integration report §1: creature race 17, natural
attack 8, weapon-with-no-codex-row 7, weapon-attack-total 5, casting-total 4, and 2 each in four others). Not re-derived here.

### 2.3 Ruled rows

By ruling (ledger decision text joined to `ruled_rows.tsv`'s decision column:
`cd scripts/oracle_harness/pcg_import_parity && awk -F'\t' 'NR==FNR{if(FNR>1)m[$3]=$1;next} FNR>1{print m[$6]}' ruled_rows.tsv explained.tsv explained_desktop.tsv | sort | uniq -c`):

| Ruling mechanism | Rows |
|---|---|
| shield-as-a-weapon-line | 91 |
| thrown-weapon-line / weapon-damage-ability (same decision text; the join cannot split them) | 23 |
| psionic-manifesting-numbers | 9 |
| casting-no-engine-row | 8 |
| gear-weight-not-read (spiked gauntlet) | 5 |
| class-granted-bonus-feats (keen + Improved Critical) | 5 |
| two-weapon-penalty-not-in-the-weapon-row | 3 |
| pcgen-omits-the-armour-check-penalty (Q-E1.7-8) | 3 |
| pcgen-omits-a-worn-item-skill-bonus (Q-E1.7-9), domain-slot-counted-apart (Q-E1.7-2), class-list-spell-codex-lacks | 2 each |
| item-outside-the-equipment-set (Q-E1.7-6), pcgen-lists-a-both-hands-item-twice (Q-E1.7-10), carried-weapon-attack-as-if-wielded (Q-E1.7-4), casting-total-unattributed | 1 each |

Total 157 (`wc -l explained*.tsv` less the 2 headers). 147 cite "answer 1, decisions.md §7.11 (<book rule>)"; 10 cite a Q id.
**Ruled rows without a rule citation: 0.** `awk -F'\t' 'FNR>1 && ($6=="" || $6 !~ /(Q-[A-Z0-9.-]+|answer [0-9]+)/)' explained*.tsv | awk 'END{print NR}'` -> 0.
The G1 / E4.13n5 clause as written on this branch (it accepts `answer 1, decisions.md §7.11 \([A-Z]`, per D-41) prints 0.
Note: `tranche-47`'s copy of `acceptance-and-verification.md:53` still has the old regex, which prints 147.
The branch copy wins at merge, but the two differ today.

Open ledger gaps (not edited):
- 2 rows look ruled but miss their pattern: `pf_Paladin weapon.stake_thrown_wood.damage` (pattern needs `_thrown.damage`)
  and `ninja weapon.shuriken.damage`. Owner `ruled_rows.tsv`. XS.
- `ruled_rows.py --check` exits 0 but prints `0 ruled rows` for both ledgers and cannot see a stale row (integration
  report §1). Owner `ruled_rows.py`. S.

## 3. The board: the 40 cards not complete on this branch

Rule (§7.11): a card is complete when every mechanism it owns has 0 rows or only ruled rows, **and** the full suite
is green. The suite is not green, so **no card can close now.**
Rows per card: `awk -F'\t' 'NR==FNR{if(FNR>1)c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n)print k"\t"n[k]}' docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv $D | sort`.

### 3.1 Can close once the suite is green (0 rows; acceptance checked as noted)

| Card | Rows | Acceptance on this branch |
|---|---|---|
| E4.13i | 0 | row-only acceptance; no mechanism left |
| E4.13n4 | 0 | `grep -ic chancesavior tests/fixtures/pcg_characters/differences-*.tsv` -> 0 and 0. Record in `src/rules_core/trait_effects.rs:1014`, blacklist line `ogl-pi-blacklist.md:302`, test `chance_savior_contributes_two_initiative` |
| E4.13n2 | 0 | 0 rows. Receipt's one remainder is applied (`grep -n skillRows apps/desktop/src/characterHub/CharacterSheet.tsx` -> 172, 532). Receipt still says partial: the close commit must update it |
| E5.2 | 0 | the awk prints 10 (acceptance says 9; E5.3 added a row, so close under E5.3's form). Both named tests `... ok` in `$H/closeout/logs-four/desktop.log` |
| E5.3 | 0 | awk 10, `grep -c 'waits on the operator'` 0, the hub and three print `tabled_caster` tests ok in the same log |
| E5.4 | 0 | `a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level ... ok` (ingest-full rerun) |
| E4.6 | — | `python3 -I scripts/pcg_line_census.py --check` exit 0 (`custom-wrong=0`, sample files not read); `e4.6/pcg-line-routing.tsv` committed; both `pcg_import_notes_*` tests ok. The local 38-sample read was not done |

### 3.2 Cannot close even when green, with the reason

| Card | Rows | Reason |
|---|---|---|
| E4.2 | 0 | Receipt `complete` and `multiclass-members.tsv` awk prints 0; census test ok in the slow rerun. But D4 (#2) is a mix that joins and does not compute. Also board drift (row says `todo`) and its UI smoke row was not run |
| E4.4 | 0 | `every_committed_character_imports_with_no_import_errors` and the Skald-spell test are ok. But the acceptance names "2 lines in `STILL_REFUSED`" and no `STILL_REFUSED` exists now (`git grep -n STILL_REFUSED -- apps src crates` is empty); the lead must restate it as 0. `CODEX_SAMPLE_DIR` run and UI smoke row not run |
| E4.5 | 0 | All six `import_report_*` tests ok. UI smoke rows `import-errors-section` and `import-report-decline` **do not exist** (`grep -c '"import-errors-section"' apps/desktop/scripts/ui-smoke/spec.json` -> 0). M |
| E4.7 | 0 | `list (a): 0 rows of 8468` (run here). Receipt `partial`. `rules_tables_package --check` and `gen_settled_corpus --check` (cargo bins) and the local potion sample not run |
| E4.8 | 0 | `equipment_name_census.py --check` **exits 1**: list (b) has 1 `in our data, not matched` line, `Heavy Steel Shield (Base)`. `python3 -m unittest scripts/tests/test_equipment_name_census.py` **fails**: last table `MELEE_TACTICS_TOOLBOX_GAP_ROWS`, pinned `BEGINNER_BOX_GAP_ROWS` (a pin the newest books moved; not in verify.sh). The census is not committed at `artifacts/epic_4/e4.8/`. S |
| E4.11 | 0 | `python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox` **exits 1**: AA2 is missing from `race_resolver.rs` race books and `ingest_race_traits.rs` sources (2 faults, 5 count lines). Plus #4, #7 and #8 above. `book_census.py --check` exits 0; `the_two_new_books_items_resolve` ok |
| E4.12 | 0 | `starter_seed` tests ok in the desktop rerun; `grep -q -i 'starter character' docs/governance/ogl-pi-blacklist.md` exits 0. UI smoke row and G-6 clauses not run |
| E4.13n5 | 0 own | The ruled clause prints 0 and the six Q mechanisms have 0 rows. Depends on E4.13d, f, h, j, which are open |
| E5.1 | 0 | Receipt `partial`. Name gate: `git diff origin/develop...HEAD \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes` -> **2 hits**, both on `data/starfinder-1e/sheet_rules/armory/equipment_modifier/ (the one record the E5.1 receipt names)` (the receipt's open lead ruling). UI smoke row not run |
| E5.MC | — | G7's non-cargo parts pass (awk 10, grep 0, `monster_class_census.py --check --tsv .../epic_0/monster-kit-classes.tsv` exit 0). Needs the green full gate and the name gate at 0 (E5.1) |
| E4.13b 26, c 22, d 23, e 88, f 59, g 68, h 51, j 13, k 13, m 7, n1 22, o 49, p 35, q 1 | as listed | rows left (section 2.2); none is all-ruled |
| E4.13l1 | 111 | creature race; no ruled escape |
| E4.13l2 | 59 | drone values; no ruled escape. Its tests (`a_drone_file_with_no_mechanic_...`) are ok |
| E4.13 | 39 own + all | thrown 17, casting-unattributed 13, natural-attack 9; and every card above |
| E4.MC, E7.1-E7.5 (and E7.6 on `tranche-47`) | — | gates after the cards above |

### 3.3 Exact list of card ids the lead may set to complete

**None.** Board fix allowed now, not a completion: E4.2's row is board drift (receipt `complete`); it still waits
on D4 and the green suite. This branch's kanban lacks E7.6: merge `tranche-47` before the board count is quoted.

## 4. Batch 4 work list, by file (one writer per file)

Row figures are upper bounds; a row closes only when the value equals PCGen's.

| # | Files only this packet writes | Work | Rows / tests | Tier, size |
|---|---|---|---|---|
| Q1 | `crates/codex-ingest/src/pcgen_import/{ir_converter.rs,sheet_rule/**,convert.rs}`, `data/sheet_rules/**` (one regeneration); `lst_parser/equipment.rs` + `data/corpus/**` only with the lead's grant | #3 Bracers twin (S). #5 D2 (S-M). #7 aquatic combatant (S). #8 AA2 prices (M, grant or ruling). Class-feature `SPELLS` as `#spell` lines (M). Masterwork-tools chain (S-M). Resistance grant edges (S-M). Darkwood/Celestial `.COPY=` weights (M, grant) | 4 tests; ~70 rows | opus, M-L |
| Q2 | `src/rules_core/pilot_compute/{spellcasting.rs,class_casting_tables.rs,spellcasting/spell_use.rs,class_wizard_prepared_spellbook.rs}` | #1 ring test (XS). Item spell DC rows (35). Class SLA `spell_use` rows after Q1 (41). KNOWNSPELLS engine side, arcanist, D-43 (13 + 2) | 1 test; ~90 rows | opus, M |
| Q3 | `src/rules_core/{pilot_compute_corpus.rs,damage_total.rs,equipment_effects.rs}`, `pilot_compute/{combat.rs,feat_pillar_and_pool_aggregation.rs,class_shared_core.rs,multiclass_fold.rs,class_monk.rs}` | #2 D4 (S). Worn ranged bonus on every ranged line and the baseline (43 + 22 + 22 overlap). Armour nonproficiency on attacks (10). Bow competence (6). Shield-bash nonproficiency (1). Worn EQMOD stated bonuses into skills (17). AC Dex cap, natural armour, item AC (12). Mithral ACP (14 + 5) | 1 test; ~150 rows | opus, M |
| Q4 | `apps/desktop/src-tauri/src/{character_hub.rs,character_custom.rs,corpus_ingest_diagnostic.rs,sf_sheet_print.rs}` | #4 book rows (S). Class speed and armour slow (14). Perform family row (from unowned-3 F if any row is left). D2's print side if Q1 decides it is the print | 1-2 tests; ~15 rows | opus, S-M |
| Q5 | `crates/codex-ingest/src/pcg_import/**` | Drone values on the import (59, L). SF gear weights by bulk, SF class features, bulk/credits (30). Feat targets and default-seeded feats/spells (18). TEMPBONUS Power Attack line (8). Copies per EQUIPSET entry (~30, after the lead's J choice) | ~145 rows | opus, L |
| Q6 | `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`, `scripts/oracle_harness/pcg_import_parity/**`, `docs/.../e0.3/classify.py` | `ruled_rows.py` stale-row check (S). 2 pattern misses (XS). Two-weapon iterative read (12). `_natural_` amulet misname (1). D-41 candidates once the rule text is read (vitalist level 0, splash Strength) | ~20 rows | sonnet, S |
| Q7 (chain, after Q1 and Q3 merge) | the creature-race path (new file under `src/rules_core/pilot_compute/`, call lines Q3 hands over) | unowned-3 §A steps 5-10: size, natural armour, natural attack lines, fly, SR, DR, senses, load, spell times | 111 rows | opus, **L, long pole** |
| Q8 | `scripts/verify.sh` (`gate` token), `scripts/tests/test_equipment_name_census.py`, `src/rules_core/race_resolver.rs`, `crates/codex-ingest/src/bin/ingest_race_traits.rs`, `apps/desktop/scripts/ui-smoke/spec.json` | `--no-fail-fast` on the desktop stage (XS). Census test pin (XS). AA2 in the two race lists (S). Heavy Steel Shield (Base) match (S). Add the two missing UI smoke rows with a `.pcg` fixture (M). Door lock limit vs a 5.6 h run (integration report §2) | 1 stage, 2 checks | sonnet, S-M |
| Q9 | generated, integration only | `SF_SHEET_FIXTURES_WRITE=1` after D2; lists, table, ledgers; test inventory | 1 test | haiku |
| L | lead and operator | E5.1 name-gate ruling. AA2 price ruling or `data/corpus` grant. Mount-stowed weapon (J a/b). E4.4 acceptance restated to 0 `STILL_REFUSED`. E4.2 board row. Merge `tranche-47` (E7.6) into the branch | — | lead |

### 4.1 Can batch 4 be the last?

**No.** Plainly:

- **Green suite: yes, in reach.** 7 causes, all XS-S except AA2 prices (M, needs a ruling). But the desktop stage must
  get `--no-fail-fast` first, or more hidden failures may be waiting behind the bin tests.
- **Rows to 0: no.** 686 rows remain. Batch 3 cut 531 (44%) with 7 packets and a chain. Two remainders are new engine
  features with no ruled escape: the creature race (111, serial after Q1 and Q3) and the drone values (59, L). The
  item and class spell rows (76) need a regeneration first. This is a judgement, not a measurement.
- **Cards:** even at 0 rows, E7.1-E7.6 run after E4.MC, and E4.4, E4.5, E4.12 and E5.1 need UI smoke rows that were not
  run (two do not exist yet).
- **Long pole:** E4.13l1 (Q7), then E4.13l2 (drone, Q5).
- **Realistic plan:** batch 4 = green suite + Q1-Q6 + Q8, with rows at roughly 150-250 (estimate). Batch 5 = Q7, the
  drone, the remainder, then the closure cards.

## 5. What was run and what was not checked

Run (read-only): the attribution awk over the close-out logs; the table check (`OK`); the bucket awks; the ledger joins
and the G1 clause; `ruled_rows.py --check` (exit 0, `0 ruled rows`); `equipment_name_census.py` with and without
`--check` (to the scratchpad); `test_equipment_name_census.py` (1 failure); `book_onboarding_check.py` (exit 1);
`book_census.py --check` (exit 0); `pcg_line_census.py --check` (exit 0); `monster_class_census.py --check --tsv`
(exit 0); `test_monster_class_census.py` (OK); the E5.2/E5.3 awk and grep; the name guard over
`origin/develop...HEAD` (2 hits).

Not checked:
- No cargo. The ring test fix and the Bracers fix are read from code, not run.
- The two `market_price_census` lines at the head (not reached; red in run 3).
- The 6 desktop integration suites at the head. Clippy at the head (green in run 3).
- The oracle pilot tests (they skip on a guest; repin-3 ran them locally).
- `rules_tables_package --check`, `gen_settled_corpus --check`, `--release`, every UI smoke row, the local samples.
- The 14 close-out re-pins one by one (their reruns are green).
- The 50 new rows since run 2, and the creature-race spell rows row by row.
- The rule text for D-41 candidates (vitalist level 0, splash Strength).
