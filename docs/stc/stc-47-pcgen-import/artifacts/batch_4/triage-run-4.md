# STC-47 batch 4: triage of full run 4 and its close-out

Branch `stc47/batch1`, head `2373ca0e61` (equal to `origin/stc47/batch1`; `git rev-parse HEAD origin/stc47/batch1`).
No code was changed and nothing was re-pinned. No cargo was run. `git status --porcelain` printed 0 lines before and
after. Every verdict comes from the logs, the dumps, the table, and reading the code. Read-only Python checks wrote only
to the scratchpad. No retro event was written.

Since run 3, `origin/tranche-47` (`11bf88a765`) carries **decisions §7.13** (operator, 2026-12-12). Batch 4 is the last
batch of STC-47. The rows batch 4 leaves go to STC-48. A card with rows left closes as "moved". A red test and the
closure cards do not move. It is merged into this branch (`git merge-base --is-ancestor origin/tranche-47 HEAD` is true;
`grep -c '§7.13' docs/stc/stc-47-pcgen-import/decisions.md` prints 1). So section 4 is the list for the STC-48 epic,
plus a short STC-47 tail. §7.13 names this file `artifacts/batch_4/triage-run-4.md`. The lead copies it there.

Shorthand (run from the `stc47-batch1` tree root):

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
M=docs/stc/stc-47-pcgen-import/artifacts/batch_4/after-run-4-mechanism-counts.tsv
H=/home/ubuntu/cargo-target/stc47-handoff/batch4
L=scripts/oracle_harness/pcg_import_parity
FAILED() { awk '/^     Running /{r=$2" "$3} /^test .* \.\.\. FAILED$/{print r"\t"$2}' "$@"; }
git show ba0a533aed:$D > old.tsv          # the run-3 table
eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet | grep ^export)"
```

## 0. Headline

| Figure | Value | Command |
|---|---|---|
| Stages green at `2373ca0e61` | **52 of 53. Not green.** `slow` fails | `grep -a -E '^    (PASS\|FAIL)' $H/integ4/verify-text.log $H/closeout/rerun.log` (51 PASS in run 4; the rerun gives package-name-guard PASS, slow FAIL) |
| Failed test lines at the head | 1 test at the head. The rerun log has 4 lines, at `2e4b3f26ad`; 3 of them are the description total that `2373ca0e61` re-pinned | `FAILED $H/closeout/logs/*.log` |
| Verdicts | 1 defect (it waits on D-49). 3 moved pins, applied as meant. 1 test-code defect, fixed | section 1 |
| Shipping code changed by the close-out | none. 3 files, all test or pin lines | `git diff --stat 32afcb94d6 HEAD` -> `3 files changed, 13 insertions(+), 8 deletions(-)` |
| Difference rows | 686 -> 504 (-182) | `awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' $M` |
| Table check | `504 rows, 32 mechanisms, 14 cards: OK` | `python3 scripts/oracle_harness/check_difference_table.py $D --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md --counts` |
| Row moves (by build and field against `old.tsv`) | 238 gone, 33 into the ledger, 89 new, 2 renamed within the table | section 2.1 |
| New rows from one cause | **84 of 89**: a load armour-check penalty of -3 on 6 builds | section 2.2 |
| Ruled ledger rows | 189 (import 12, sheet 177). 0 lack a rule citation. The G1 ruled clause prints 0 | section 2.3 |
| Board | 19 of 59 complete; 40 todo | `awk -F'\|' '$2~/[A-Z]/&&$2!~/ID/{gsub(/ /,"",$5);s[$5]++} END{for(k in s)print k,s[k]}' docs/stc/stc-47-pcgen-import/kanban.md` |
| Cards the lead may set complete now | **none** | the suite is not green (§7.11; §7.13 keeps that rule) |
| D-49 count, re-derived | 783 names, 494 winners move, **62 change a number** | `VARIANT="mythic_adventures pathfinder_unchained" python3 -I $H/d49count.py \| head -4` |

Notes on the close-out and the integration report:

- **The two D-49 figures differ by predicate. Neither is wrong.** Q3b (`$H/Q3b-lookup-order.md`) counts 102: every
  numeric leaf of the record file differs, and variant books are included. The close-out counts 62: the sorted
  `(sibling suffix, value, target)` of the rules differs, with the Mythic and Unchained lines left out (68 with them).
  Both are over D-49's limit of 20. I re-ran `d49count.py` and got 783 / 494 / 62. The feat kind holds 1 of the 62
  names (`awk -F'\t' '$1=="feat"' $H/d49-names-that-change-a-number-no-variant-lines.tsv` -> `aquatic_combatant`).
- **The description total was proven in 1 of its 3 binaries.** `2373ca0e61` was proven only in `market_counts`. The
  same module is compiled into `src/main.rs` and `market_price_census`, so the same source passes there. This was not run.
- **The 84 new load rows test the Elowen re-pin's premise. They do not refute it.** The re-pin says the worse of the
  armour and load penalties applies, which is CRB Table 7-4. That is right. Elowen's Medium load is asserted by a
  passing test. But on 5 other builds Codex finds a heavier load band than its own sheet shows (section 2.2).

## 1. Every failed test at the close-out head

| # | Test (suite) | Verdict | Cause | Owner file | Size |
|---|---|---|---|---|---|
| 1 | `rules_core::pilot_compute::feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted` (slow, root `unittests src/lib.rs`) | **defect**, waits on a ruling (D-49 stop) | (43,39,2,0,2) vs (43,40,2,0,1). `SheetRulePackage::find` (`src/rules_core/sheet_rule.rs:1340`) takes the core book first, then the lexicographically first book. `feat:aquatic_combatant` resolves to `melee_tactics_toolbox` (value `Text`) and not to `ultimate_wilderness` (Number 2, Skill swim). So +2 Swim is lost. A re-pin would accept the loss, so it is not a pin | `src/rules_core/sheet_rule.rs` `find`. Narrow fix: the one feat record. Wide fix: a runtime book-date table, about 30-60 lines plus a test (close-out estimate), and it moves 62 names | S narrow, M wide, **lead/operator** |
| 2 | `equipment_catalog::tests::description_coverage_is_pinned_per_book` (desktop, 3 binaries) | **moved pin as meant**, applied (`2e4b3f26ad`, `2373ca0e61`) | `ba0a533aed` serves a record its `#spell` lines' words when the record has no words of its own. UE 565 -> 587, ISG 136 -> 138, total 5646 -> 5670 | `apps/desktop/src-tauri/src/equipment_catalog.rs` | XS, done |
| 3 | `print::blocks::print_pf_blocks::print_pf_blocks_every_ranked_skill_prints_the_load_responses_total` (desktop) | **moved pin as meant**, applied (`2e4b3f26ad`) | `e458063eae` adds the load to `armor_check_penalty_from_corpus`. Elowen's Medium load -3 is worse than her Chain Shirt's -2 (CRB Table 7-4). It passed in the rerun | `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs` | XS, done |
| 4 | stage `package-name-guard` (`test_classify.py:7`, `package_path_read 0 -> 1`) | **defect in test code**, fixed (`2e4b3f26ad`) | the test loaded `classify.py` by a literal package path. It now uses the `stc-*-pcgen-import` glob. PASS in the rerun | `scripts/oracle_harness/pcg_import_parity/test_classify.py` | XS, done |

Counts: 4 failed tests in run 4 (`FAILED $H/verify-logs/*.log` -> 5 lines; the description test appears 3 times) plus 1
stage. At the head, 1 is left (#1). All of run 3's failures passed in run 4: the 7 tests, `market_price_census`, and
the desktop stage now reaches its integration suites (7 `Running` lines).

## 2. The difference table after run 4

### 2.1 By bucket

Each line: `awk -F'\t' '!/^#/&&!/^mechanism/&&(<cond>){n++;b+=$2;a+=$3} END{print n,b,a}' $M`.

| Bucket | Condition | Mechanisms | Rows run 3 -> run 4 |
|---|---|---|---|
| Closed | `$2>0&&$3==0` | 5 | 108 -> 0 |
| Partly closed | `$3>0&&$3<$2` | 9 | 284 -> 161 |
| Unchanged | `$2>0&&$3==$2` | 17 | 185 -> 185 |
| Grew | `$2>0&&$3>$2` | 6 | 109 -> 158 |
| New | `$2==0` | 0 | 0 |

What happened to each run-3 row. I keyed rows by (build, field) and looked each one up in the new table and in the new
ledger:
`awk -F'\t' 'FILENAME==ARGV[1]{if(FNR>1)n[$1"\t"$2]=$5;next} FILENAME==ARGV[2]{if(FNR>1)r[$1"\t"$2]=1;next} FNR>1{k=$1"\t"$2; f=(k in n)?(n[k]==$5?"same":"->"n[k]):((k in r)?"ruled":"gone"); print $5"\t"f}' $D $L/explained_desktop.tsv old.tsv | sort | uniq -c`.

| Fate | Rows | What it is |
|---|---|---|
| gone (in neither the table nor the ledger) | 238 | real closure by engine or data. One exception: 3 rows were renamed and still differ. The pf_Paladin Power Attack line `attack_flail_handed_heavy_power_two` (8 rows, `weapon-row-names-the-base-weapon`) is now `flail_heavy`: 5 rows agree and 3 differ (attack 10/12 and 5/7, damage +13/+7; Power Attack is not applied). Net real closure is about 235 |
| into the ledger, new rulings | 26 | **relabel by ruling, not closure**: item-spell-numbers 22 (item spell DC), casting-total-unattributed 4 (arcanist per day) |
| into the ledger, existing ledger rows | 7 | **relabel**: the ledger already held these rows, and the table now leaves them out (weapon-with-no-codex-row 5, thrown-weapon-line 1, weapon-damage-ability 1) |
| renamed within the table | 2 | **relabel**: natural-attack-as-a-gear-line -> gear-weight-not-read 1 (the pf_Rogue amulet); weapon-with-no-codex-row -> weapon-damage-ability 1 |
| same | 413 | still open |
| new (absent from `old.tsv` by build and field) | 89 | section 2.2 |

Check: 686 - 238 - 33 + 89 = 504.

The closed bucket, row by row: baseline-attack-figure 22, total-parts-no-engine-row 22, weapon-row-names-the-base-weapon
16 (3 of them renamed, above), second-copy-of-a-weapon 13, item-spell-numbers 35 (13 real, 22 ruled). Real closure in
the bucket is 108 - 22 ruled - 3 renamed = 83.

### 2.2 New and grown rows: one cause for 84 of 89

New rows by mechanism: skill-parts 37, armour-check-penalty 21, worn-item-skill-bonus 16, armour-and-shield-lines 6,
weapon-attack-total 4, armour-class-dexterity-part 4, weapon-damage-ability 1. By build: pf_Rogue 22, summoner 16,
oracle 16, skald 10, fighter 10, brawler 10, pf_Paladin 3, ninja 2.

**84 rows (the 6 builds) have one shape.** Codex applies an armour-check penalty of -3 to every Strength and Dexterity
skill, caps max Dex at 3 and sets `armor_check` to -3. PCGen does none of this. -3 and a cap of 3 are the Medium-load
row of CRB Table 7-4. The source is `e458063eae`, which feeds `carried_load(input, corpus)` into
`armor_check_penalty_from_corpus` and `max_dex_cap_from_corpus` (`src/rules_core/pilot_compute_corpus.rs:1141-1174`).
That function carries its own limit: `// shortcut: each copy weighs one bundle and no container lightens it ... pass
the sheet's load once one does.`

The evidence that the engine re-derives a heavier load than the sheet:

- On 5 of the 6 builds, no `carried.load` row differs. The sheet's load band equals PCGen's.
  `awk -F'\t' '$2=="carried.load"' $D` prints only oracle. Carried weights agree within 0.02 lb on pf_Rogue and the
  fighter.
- On brawler, Codex disagrees with itself. `defense.armor_check_penalty` is 0, but `skill.total.acrobatics` says
  "armor check penalty -3" (`$H/parity-out/desktop/brawler.rows.tsv`). The fighter shows -1 against -3.
- Oracle is different. Its sheet load differs too (Light vs Medium, carried 41.56 vs 61.06), so those 16 rows follow
  gear weights (`gear-weight-not-read`).

This is a twin under `decisions.md §29.2`: a rules number re-derived beside the sheet's own. I did not trace why the
brawler's two rows differ when both call the same function. Fix: pass the sheet's load (or the corpus encumbrance
with containers and bundles) to these two functions. Owner `src/rules_core/pilot_compute_corpus.rs` and the two
callers in `apps/desktop/src-tauri/src/character_hub.rs:3713, 4225`. S-M. It closes up to 84 rows, 68 of them on the
5 builds whose loads agree.

The other 5 new rows: pf_Paladin `flail_heavy` 3 (Power Attack, above) and ninja `cold_iron_wakizashi` 2 (12/10 vs 7/5;
Weapon Finesse in two-weapon, a cause known from run 3).

Grown mechanisms, for that reason: skill-parts 26 -> 49, armour-check-penalty 14 -> 21 (the 14 mithral rows closed and
21 load rows arrived), worn-item-skill-bonus 3 -> 19, armour-and-shield-lines 5 -> 6, weapon-damage-ability 5 -> 6
(renamed row plus the flail). gear-weight 56 -> 57 is the 1 renamed row.

### 2.3 Why the rest is open (sample rows and the dump)

Row shape: `awk -F'\t' -v m=<mech> '$5==m' $D | cut -f1-4`; by build: `awk -F'\t' -v m=<mech> '$5==m{print $1}' $D | sort | uniq -c`.

| Mechanism (run 3 -> 4) | Card | What is left | Owner file, size |
|---|---|---|---|
| creature-race-not-on-the-sheet 111 -> 100 | E4.13l1 | all pf_goldielocks: abilities (bite, claw, crush, blindsense, DR, darkvision ...), spell times, natural attack lines, the Colossal quadruped load (repin-4 R6), Fly | the creature-race chain (`src/rules_core/pilot_compute/`), the HD band in `convert.rs`. **L, long pole** |
| drone-values-not-on-the-import 59 -> 59 | E4.13l2 | every drone value is absent on the Codex side | `crates/codex-ingest/src/pcg_import/**` + print, or a ruling (`$H/Q5-drone.md`). **L** |
| gear-weight-not-read 56 -> 57 | E4.13e | 33 PF value rows (darkwood buckler 2.5/5, winged boots 2/1, alchemist kit 24/5, dueling gloves 0/0.01), 23 SF rows absent on the Codex side, 1 absent on the PCGen side | `.COPY=` EQMOD loss (lst parser + `data/corpus`, needs a grant); SF bulk reader in `crates/codex-ingest/tests/pcg_import_parity.rs`. M |
| special-ability-no-engine-row 53 -> 53 | E4.13g | resistances 13 (cold 4, electricity 4, fire 3, acid 2), skilled 4, trapfinding, rage/standardrage, bonusfeats, ... | converter grant edges; reader names. S-M |
| skill-parts-no-engine-row 26 -> 49 | E4.13b | 37 load rows (2.2); bard Knowledge parts 4; cryptic/gunslinger `perception.misc` with Codex 3 higher (check them against Q-E1.7-9's pattern) | `pilot_compute_corpus.rs` (load); the Knowledge reader. S |
| load-and-carried-weight 32 -> 32 | E4.13e | 31 `carried.weight` rows follow the gear weights; oracle load | closes with gear weights. S after them |
| weapon-attack-total 43 -> 21 | E4.13f | marksman 8, kineticist 6 (Codex 1 higher on cold-iron dagger lines), ninja 4, pf_Paladin 2, shifter 1 | `pilot_compute_corpus.rs`, `feat_pillar_and_pool_aggregation.rs` weapon lines. M |
| armour-check-penalty 14 -> 21 | E4.13d | all 21 are load rows (2.2) | as in 2.2. S-M |
| worn-item-skill-bonus 3 -> 19 | E4.13j | 16 load rows; cryptic and gunslinger Perception with Codex 3 higher | as in 2.2; the Perception pair is the Falcon's Aim +3, which PCGen omits (candidate for Q-E1.7-9). XS-S |
| weapon-with-no-codex-row 31 -> 10 | E4.13o | skald shifter claw line 8 (absent on the Codex side), alchemist acid / alchemist's fire attack 5/4 (Throw Anything +1, rule text not read) | `pilot_compute_corpus.rs` natural-attack lines; `damage_total.rs`/`combat.rs`. S-M |
| natural-attack-as-a-gear-line 9 -> 8 | E4.13 | goldielocks bite, claws, tail slap as gear lines | with the creature race. S |
| per-spell-numbers-no-engine-row 41 -> 7 | E4.13h | pf_Paladin prepared `times` 2, psion Detect Psionics 2, unchained_summoner SLA 3 | `spell_use.rs`; psion KNOWNSPELLS (`convert.rs`, regeneration). S-M |
| casting-total-unattributed 13 -> 6 | E4.13 | hunter known 5 (1 low at each level), vitalist level 0 known 1 | `class_hunter_cavalier_swashbuckler.rs` (row rename moves pins); vitalist is a D-41 candidate. S-M |
| weapon-damage-ability 5 -> 6 | E4.13o | composite longbow Str rating (hunter, marksman, 1 each), pf_Paladin alchemical silver longsword and flail, shifter gauntlet, pf_Rogue | `damage_total.rs`. S |
| armour-and-shield-lines 5 -> 6 | E4.13d | all 6 load rows | 2.2 |
| spell-only-codex-holds 6, feat-only 5, feat-target-not-resolved 4, feat-target-only 3, starfinder-ability-names 5, starfinder-bulk-and-credits 2 (unchanged) | E4.13h, g, m | default-seeded spells/feats; chooser targets; sf_mechanic features; SF bulk | `crates/codex-ingest/src/pcg_import/**`. S each |
| armour-class-dexterity-part 6 -> 4 | E4.13j | pf_Rogue ac, ac.ability, flatfooted, touch: the load cap (2.2) | 2.2 |
| class-speed-bonus 13 -> 3 | E4.13k | barbarian 50/40, drizzt 40/30, oracle | `character_hub.rs` `land_speed_row`. S |
| natural-armour-bonus 3, armour-or-shield-bonus 3, class-granted-bonus-feats 3, casting-no-engine-row 2, class-spell-not-imported 2, thrown-weapon-line 17 -> 2, item-granted-skill-ranks 1, psionic-manifesting 1, armour-or-load-slows 1 | j, d, g, h, h, E4.13, j, q, d | sorcerer amulet 4/2; warpriest +4 shield 7/6; keen crit 2 + Brew Potion; oracle per_day 0, wizard known 0; Heal, Detect Psionics; `#2` thrown copies' damage; headband ranks (pf_Rogue Knowledge Geography 14/3); vitalist level-0 DC | S each |

### 2.4 Ruled rows

By ruling (the ledger decision text joined to `ruled_rows.tsv`'s decision column:
`cd $L && awk -F'\t' 'NR==FNR{if(FNR>1)m[$3]=$1;next} FNR>1{print m[$6]}' ruled_rows.tsv explained.tsv explained_desktop.tsv | sort | uniq -c`):

| Ruling mechanism | Rows |
|---|---|
| shield-as-a-weapon-line | 91 |
| weapon-damage-ability (with thrown-weapon-line's text, which the join cannot split) | 24 |
| item-spell-numbers (new this run) | 22 |
| psionic-manifesting-numbers | 9 |
| casting-no-engine-row | 8 |
| weapon-with-no-codex-row, gear-weight-not-read, class-granted-bonus-feats | 5 each |
| casting-total-unattributed (4 new arcanist) | 4 |
| pcgen-omits-the-armour-check-penalty | 3 |
| two-weapon-penalty-not-in-the-weapon-row (1 stale row removed by `--stale`), pcgen-omits-a-worn-item-skill-bonus, domain-slot-counted-apart, class-list-spell-codex-lacks | 2 each |
| thrown-weapon-line, pcgen-lists-a-both-hands-item-twice, item-outside-the-equipment-set, carried-weapon-attack-as-if-wielded | 1 each |
| (no join) | 1: `bloodrager spells.bloodrager.casterlevel`, whose text is the first sentence of casting-total-unattributed's two-sentence decision. It is cited. The join misses it because the strings differ |

Total 189 (`wc -l $L/explained*.tsv` less 2 headers; `python3 -I $L/ruled_rows.py --check` prints 177 and 12, exit 0).
**Ruled rows without a rule citation: 0.**
`awk -F'\t' 'FNR>1 && ($6=="" || $6 !~ /(Q-[A-Z0-9.-]+|answer [0-9]+)/)' $L/explained*.tsv | awk 'END{print NR}'` -> 0.
The G1 / E4.13n5 clause on this branch prints 0. This branch's `acceptance-and-verification.md:53` differs from
`origin/tranche-47`'s (the D-41 `answer 1` form), and the merge keeps the branch copy.
Rows of ruled mechanisms that the fields patterns do not take are listed in integration report §1 (gear weight 57,
weapon-with-no-codex-row 10, ...). I did not re-derive them.

## 3. The board: the 40 cards not complete

Rule: §7.11 says a card is complete when its mechanisms have 0 rows or only ruled rows **and** the full suite is green.
§7.13 adds that a card with rows left closes as "moved": its open part becomes an STC-48 card that names the
mechanism, the rows and the owner file. The red test does not move. **The suite is not green, so no card closes now.**
Rows per card: `awk -F'\t' 'NR==FNR{if(FNR>1)c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n)print k"\t"n[k]}' docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv $D | sort`.
`LEFT <id>` is the epic-breakdown command (line 1606).

### 3.1 Can close once the suite is green (0 rows; acceptance met on this branch as far as it runs without cargo)

| Card | Rows | Acceptance on this branch |
|---|---|---|
| E4.13c | 0 | `LEFT E4.13c` -> 0. All 22 total-parts rows are gone and none went to the ledger (2.1). The row-only acceptance is met |
| E4.13n1 | 0 | `LEFT` -> 0. The 22 baseline rows are gone with no ledger rows. The named "print test and sheet test" were not identified here; the closing commit names them |
| E4.13p | 0 | `LEFT E4.13p` -> 0 (`E4_13p_OK`). 13 rows were closed by the engine and 22 are ruled with the D-41 citation |
| E4.13i | 0 | `LEFT` -> 0; row-only acceptance |
| E4.13n4 | 0 | `LEFT` -> 0. The record, blacklist row and test exist (run 3, unchanged) |
| E4.13n2 | 0 | `LEFT` -> 0. Its receipt still says `partial`. The remainder (`skillRows` in `CharacterSheet.tsx`) was applied in run 3. The close commit updates the receipt |
| E4.13n5 | 0 | the G1 ruled clause prints 0, and the six Q mechanisms have 0 open rows. It depends on E4.13d, f, h, j. Under §7.13 those close as "moved", so n5 can close with them |
| E4.6 | — | `pcg_line_census.py --check` exits 0 (`custom-wrong=0`; samples not read). `e4.6/pcg-line-routing.tsv` is committed. `pcg_import_notes` 2 ok in run 4. The local 38-sample read was not done |
| E5.2 | 0 | the awk prints 10. The acceptance says 9, but E5.3 added a row, so it closes under E5.3's form. `a_spell_past_the_known_count_of_a_tabled_caster` and `a_monster_class_is_refused_to_a_race_its_prerace_does_not_name` are ok in run 4 |
| E5.3 | 0 | awk 10, `grep -c 'waits on the operator'` 0, `tabled_caster` 11 ok in run 4 |
| E5.4 | 0 | `a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level ... ok` (run 4 ingest-full) |

### 3.2 Cannot close now even when green, with the reason

| Card | Rows | Reason |
|---|---|---|
| E4.4 | 0 | `every_committed_character_imports_with_no_import_errors` ok. `git grep STILL_REFUSED` is empty, and the acceptance on this branch now says so. **Not run:** the `CODEX_SAMPLE_DIR` part (local) and the UI smoke row |
| E4.5 | 0 | `import_report_` 6 ok. The two UI smoke rows now exist (`grep -c '"import-errors-section"' apps/desktop/scripts/ui-smoke/spec.json` -> 2, `"import-report-decline"` -> 1), but **were not run** (`RUN_DESKTOP_AGENT=g3 ... --only import-errors-section,import-report-decline`) |
| E4.7 | 0 | `list (a): 0 rows of 8468`. Receipt `partial`. `rules_tables_package --check` and `gen_settled_corpus --check` (cargo bins) were not run |
| E4.8 | 0 | `equipment_name_census.py --check` **exits 1**: list (b) has 1 `in our data, not matched` line, `Heavy Steel Shield (Base)`. `test_equipment_name_census.py` now passes (9 OK). S |
| E4.11 | 0 | `book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox` **exits 1**. The fault is `adventurers_armory_2 race_corpus_books src/rules_core/race_resolver.rs`. `cc1ddddc74` took AA2 out of the race list because it holds no race record (`ls data/corpus/adventurers_armory_2/_settled/` -> `equipment.json`). The checker demands a list entry the data cannot satisfy: the **checker** is wrong, or the acceptance needs a lead restatement. `book_census.py --check` exits 0. `the_two_new_books_items_resolve` ok. XS-S |
| E4.12 | 0 | `starter_seed` ok in run 4. The blacklist grep exits 0. The name gate gives 0 hits. **Not run:** the UI smoke row `load-restore-starter-characters` (it exists, count 1) |
| E5.1 | 0 | The name gate is now clean (`git diff origin/develop...HEAD \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes` -> 0 hits; run 3 had 2). `a_monster_race_holds_its_racial_hit_dice_as_class_levels` ok. Receipt `partial`: the screen read and UI smoke row were not done |
| E5.MC | — | G7's non-cargo parts pass: awk 10, grep 0, `monster_class_census.py --check --tsv .../epic_0/monster-kit-classes.tsv` exit 0 with the oracle. It needs the green gate and E5.1 |
| E4.13b 49, d 31, e 89, f 21, g 68, h 17, j 27, k 3, m 7, o 16, q 1, l1 100, l2 59, E4.13 16 own | as listed | rows left and none all-ruled. **Under §7.13 each closes as "moved"** once the suite is green and its STC-48 card (mechanism, rows, owner file) is written into `forward-scope-register.md` and the STC-48 package |
| E4.MC, E7.1-E7.6 | — | closure cards. They run after the cards above |

### 3.3 Exact list of card ids the lead may set to complete

**None now.** The suite is red on #1 and waits on D-49.

When the slow stage is green at one head, with no shipping-code change after it, the lead may set: **E4.13c, E4.13n1,
E4.13p, E4.13i, E4.13n4, E4.13n2** (receipt updated in the same commit), **E4.6, E5.2, E5.3, E5.4**. E4.13n5 follows
when d/f/h/j close as moved. The §7.13 "moved" cards follow once the forward-scope copy exists.

## 4. Batch 5 work list, by file (one writer per file)

**Plainly: under §7.13 there is no STC-47 batch 5.** The rows below go to STC-48 as one epic. What STC-47 still needs
before its closure cards is the short tail T. It changes no difference row except T3, which is optional.
**Yes, the tail can be the last step before E4.MC, E5.MC and E7.1 to E7.6**, if D-49 gets a ruling. Without the ruling
the red test blocks every closure card, and only the operator can clear it.

### 4.1 STC-47 tail (before the closure cards)

| # | Files only this packet writes | Work | Gate | Tier, size |
|---|---|---|---|---|
| T0 | lead / operator | **D-49 ruling**: apply to all 62 names, or narrow it (feat only = 1 name). Restate E4.11's race-list clause (AA2 holds no race) or fix the checker | — | lead |
| T1 | `src/rules_core/sheet_rule.rs` (or one record under `data/sheet_rules/melee_tactics_toolbox/feat/`) | the D-49 fix as ruled. A wide fix also re-pins whatever the 62 names move, and needs one more full run | `every_skill_bonus_feat_is_counted` | opus, S narrow / M wide |
| T2 | `scripts/book_onboarding_check.py` + its test; `crates/codex-ingest/src/lst_parser/equipment.rs` or the census match for `Heavy Steel Shield (Base)` | E4.11 checker; E4.8 list (b) line | both scripts exit 0 | sonnet, S |
| T3 (optional, lead's call) | `src/rules_core/pilot_compute_corpus.rs` (`carried_load`), `apps/desktop/src-tauri/src/character_hub.rs:3713,4225` | the load twin (2.2). It is a regression of this batch: up to 84 rows, and a wrong figure on a player's sheet | named twin test + the comparison | opus, S-M |
| T4 | receipts, `kanban.md` | E4.13n2, E4.7 and E5.1 receipts; the board rows of 3.3 | — | haiku |
| T5 | none (runs) | UI smoke rows: `import-errors-section`, `import-report-decline`, `load-restore-starter-characters`, E4.4's and E5.1's rows; the `CODEX_SAMPLE_DIR` reads (E4.4, E4.6, E4.7); `rules_tables_package --check`, `gen_settled_corpus --check` | as named | sonnet, S |
| T6 | integration | one `slow` rerun after T1 (narrow fix), or one full run after T1 wide / T3 | stage green | — |

The long pole of the tail is the D-49 ruling. The longest run in it is the slow stage, about 2.4 h
(close-out §3; run 4 measured `slow` at 8675 s by mtime difference, an estimate).

### 4.2 STC-48 epic (the 504 rows; figures are upper bounds; command: the per-card awk in section 3)

| # | Files only this packet writes | Mechanisms (rows) | Tier, size |
|---|---|---|---|
| R1 | `src/rules_core/pilot_compute_corpus.rs`, `damage_total.rs`, `equipment_effects.rs`, `pilot_compute/{combat.rs,feat_pillar_and_pool_aggregation.rs}` | the load twin if T3 is not done (84); weapon-attack-total 21; weapon-damage-ability 6; armour-or-shield-bonus 3; natural-armour 3; Power Attack on the flail line; splash Throw Anything | opus, M |
| R2 | `crates/codex-ingest/src/pcgen_import/{convert.rs,ir_converter.rs,sheet_rule/**}` + one regeneration of `data/sheet_rules/**`; `lst_parser` + `data/corpus/**` with a grant | special-ability 53 (resistance grant edges, names); gear-weight PF 34 (`.COPY=` EQMOD) and with it load-and-carried 32; per-spell 7; class-spell-not-imported 2; psion KNOWNSPELLS | opus, M-L |
| R3 | `crates/codex-ingest/src/pcg_import/**` | drone values 59 (L, or a ruling); feat-target 7, feat-only 5, spell-only 6; starfinder names 5, bulk 2 | opus, L |
| R4 | `crates/codex-ingest/tests/pcg_import_parity.rs`, `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `scripts/oracle_harness/pcg_import_parity/**` | SF bulk weights 23; the Perception pair vs Q-E1.7-9; ruled-pattern misses (integration report §1); skald natural claw line read 8 | sonnet, S-M |
| R5 | `src/rules_core/pilot_compute/{class_casting_tables.rs,class_hunter_cavalier_swashbuckler.rs,spellcasting/spell_use.rs}`, `apps/desktop/src/characterHub/spellDialogModel.ts` | casting-total 6, casting-no-engine-row 2, psionic 1, per-spell times | opus, S-M |
| R6 | `apps/desktop/src-tauri/src/character_hub.rs`, `character_custom.rs` | class-speed 3, armour-or-load-slows 1, bard Knowledge parts 4, item-granted ranks 1 | opus, S |
| R7 (chain, after R1 and R2) | the creature-race path under `src/rules_core/pilot_compute/` | creature race 100 + natural-attack gear lines 8 | opus, **L, long pole** |

Long pole of the epic: R7 (creature race), then R3 (drone). Two remainders need a ruling or a new engine feature: drone
59 and the creature race 100. Whether STC-48 closes them in one batch is a judgement, not a measurement.

## 5. What was run and what was not checked

Run (read-only): the stage greps and the attribution awk over run 4's and the close-out's logs; `git diff --stat
32afcb94d6 HEAD`; the table check (`OK`); the bucket awks; the fate join against `ba0a533aed`'s table and the ledger;
the new-row listing and the dumps of the 6 load builds; the ledger join, the citation awk, the G1 clause,
`ruled_rows.py --check`; `equipment_name_census.py --check` (exit 1, to the scratchpad); `test_equipment_name_census.py`
(OK); `book_onboarding_check.py` (exit 1); `book_census.py --check` (0); `pcg_line_census.py --check` (0);
`monster_class_census.py --check --tsv` (0, with the oracle); `test_inventory.py check` (ok, 1419); the E5.2/E5.3
awk and grep; `LEFT` for 12 cards; the name gate over `origin/develop...HEAD` (0 hits); `d49count.py` (62).

Not checked:
- No cargo. The description total is proven in 1 of 3 binaries. Slow was not rerun after `2373ca0e61`.
- Why the brawler's `defense.armor_check_penalty` (0) and skill penalty (-3) differ while calling one function.
  I did not read how PCGen treats the load penalty in its export.
- Every UI smoke row, the local sample reads, `rules_tables_package --check`, `gen_settled_corpus --check`, `--release`.
- Whether the operator-file and oracle pilot tests compared or skipped on the guest.
- E4.13n1's named print and sheet tests; the 62 D-49 names row by row; the rule text for the D-41 candidates
  (vitalist level 0, Throw Anything on splash); the patterns that miss rows of ruled mechanisms.
