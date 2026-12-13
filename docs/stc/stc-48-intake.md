# STC-48 intake (version 0.48)

Items for the requirements intake of the STC-48 package. The operator opens the package.

1. **Retire the `release_notes_path` label in the update file.** Moved here from `stc-47-intake.md` item 3 on
   2026-12-06 (operator, answering where item 3 goes: *"Only item 3 to STC-48"*; item 4 followed, see item 3
   below). Operator ruling of 2026-12-02 (`stc-44-test-and-package-hygiene/decisions.md §20`,
   `forward-scope-register.md` DEF-5). Since 0.44 the app does not need the label. The update files still carry it
   in the old form (`docs/release/<folder>/release-notes.md`) so that installed apps of 0.43 and older accept them.
   In 0.48: the release tool stops writing the label, the field leaves the schema, and the legacy string leaves the
   package-name guard's list. Precondition (operator): the test community is on 0.45.

   The code still says "retire in 0.47" for this label: `grep -n 'release-notes.md": "retire\|Retire in 0.47 (DEF-5): then'
   scripts/package_name_guard.py scripts/release/write_release_manifest.py` (2 lines, 2026-12-06). STC-47 retargets
   every "retire in 0.47" string to 0.48 (items 1 and 3 of this file), the way STC-45 card C2 retargeted 0.46 to 0.47.

   **At STC-47's close (2026-12-13, card E7.1):** STC-47 card C1 retargeted the strings. 16 lines now say "retire in
   0.48" and none says "retire in 0.47" (`git grep -n -i 'retire in 0\.48' -- scripts src apps crates tools | awk 'END{print NR}'`
   -> 16; the same with `0\.47` -> 0). No wire value was removed. **The same decision recurs at 0.48:** if the testers
   are still not on 0.45 when this item's card runs, the operator rules again whether to retire or to retarget the
   strings to the next version, as for 0.46 and 0.47.

2. **Every Paizo Pathfinder 1e book the pinned PCGen data holds is in our data.** Moved here from `stc-47-intake.md`
   item 1 on 2026-12-06 (operator chose "Import now, books to 48": STC-47 does the PCGen import, STC-48 the books).
   Operator ruling of 2026-12-03 (`stc-45-abilities-feedback/intake.md` item 7, Q-7.1: *"We should already have all
   of them in, anything missing is a huge bug"*). Pathfinder 1e only: no Starfinder, no D&D 3.0 or 3.5. The other
   publishers' books are not here: they go to their own private repo as add-on packs (`stc-47-intake.md` item 2).

   Size, from STC-45's book census (card E0.5, `stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv`): 158
   Paizo book rows, 121 of them held by none of our data. Command:
   `awk -F'\t' 'NR>1 && $1=="paizo"{p++; if($4=="none")u++} END{print p,u}' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv`
   → `158 121`. This replaces the first estimate of 263 missing folders (the census corrected it; E0.5 receipt,
   "Retro events emitted"). The census does not cover: kinds other than its six, `.pcc` includes, or monsters in
   bestiary books (E0.5 receipt, "Does not cover").

   **Open at STC-47's close (2026-12-13, card E7.1).** The count is unchanged: the census command above prints
   `158 121`. STC-48 is not opened: `test -d docs/stc/stc-48-*/ && echo opened || echo not-opened` prints
   `not-opened` (only this intake file exists). The item stays open here (STC-47 `forward-scope-register.md` F-1).

3. **Retire the other legacy wire values kept for installed apps.** Moved here from `stc-47-intake.md` item 4 on
   2026-12-06 (operator: *"My testers are not upgraded yet. I don't want to break the upgrade thing yet. That is what
   I wanted to bump"*). Lead defaults D-16 and D-20 (`stc-44-test-and-package-hygiene/decisions.md §21`, DEF-5b): the
   `tranche_id` value `STC-CODEX-SD-16` in the update and channel files, the `codex-tranche-2-5` promotion-evidence id,
   and the GitHub labels `tranche-2.5` and `sd-16-e8` (new labels by function; the old ones stay on closed issues).
   Same precondition as item 1: the testers are on 0.45 or newer. **Not met on 2026-12-06** (operator: *"My testers
   are not upgraded yet."*). The package checks it again before this item's card runs.
   At STC-47's close the six legacy values are still listed (`git grep -n -i 'STC-CODEX-SD-16' -- scripts | awk 'END{print NR}'`
   -> 6) and their notes say 0.48 (item 1). The 0.48 decision of item 1 applies here too.

4. **The import rows, names and review findings STC-47 left.** Moved here on 2026-12-13 by STC-47 decisions §7.13,
   §7.14 and §7.15 (`stc-47-pcgen-import/decisions.md`). 436 difference rows in packets R1 to R7, the 61 names of
   ruling D-51 (R8), the open review-4 findings (R9), the run gaps of the STC-47 tail (R10) and the tail review's
   findings T-1 to T-6 (R11, T-1 high). The same text is `stc-47-pcgen-import/forward-scope-register.md` §8.

   ### Epic: the import rows STC-47 left (436 rows), the 61 names, the open review findings

   STC-47 closed with 436 difference rows in its committed lists (`cat tests/fixtures/pcg_characters/difference-count.txt`
   -> 436 at `stc47/batch1` `3dc9117b4c`). STC-47 decisions §7.13 moves them here. Every row belongs to exactly one
   packet. A packet owns its files: one writer per file. Run order: R1 to R6 and R8 to R10 may start together, except
   where a card names an order. R7 starts after R1 and R2.

   **Shared commands.** Run them from the repo root. Commit `part.awk` (below) to this package as `$E/part.awk`, where
   `$E` is this epic's artifacts folder. `$D0` is the frozen STC-47 table, so each packet's population stays fixed:

   ```
   D=$(git ls-files 'docs/stc/stc-47-*/artifacts/epic_0/difference-table.tsv')
   git show 3dc9117b4c:$D > $E/stc47-table.tsv; D0=$E/stc47-table.tsv
   ROWS()  { awk -v P=$1 -f $E/part.awk $D0 | awk 'END{print NR}'; }                 # population at the start
   MECH()  { awk -v P=$1 -f $E/part.awk $D0 | cut -f5 | sort | uniq -c; }            # rows per mechanism
   LEFT48(){ awk -F'\t' 'NR==FNR{k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' <(awk -v P=$1 -f $E/part.awk $D0) tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'; }
   ```

   `part.awk`:

   ```
   # Rows of packet P:  awk -v P=R1 -f part.awk <table>     Counts:  awk -f part.awk <table>
   BEGIN{FS="\t"}
   FNR==1{next}
   {m=$5; b=$1; f=$2; p=""
    if(m~/^(creature-race-not-on-the-sheet|natural-attack-as-a-gear-line)$/) p="R7"
    else if(b=="oracle" && m~/^(armour-check-penalty|armour-and-shield-lines-no-engine-row|skill-parts-no-engine-row)$/) p="R2"
    else if(m=="gear-weight-not-read") p=(b~/^sf_/)?"R4":"R2"
    else if(m=="weapon-with-no-codex-row") p=(b=="skald")?"R4":"R1"
    else if(b~/^(cryptic|gunslinger)$/ && f~/^skill\.perception/) p="R4"
    else if(m=="skill-parts-no-engine-row" && f~/^skill\.knowledge/) p="R6"
    else if(b=="pf_Rogue" && f~/^skill\.disabledevice/) p="R1"
    else if(m~/^(weapon-attack-total|weapon-damage-ability|armour-or-shield-bonus-of-an-item|natural-armour-bonus|thrown-weapon-line)$/) p="R1"
    else if(m~/^(special-ability-no-engine-row|class-granted-bonus-feats|load-and-carried-weight-no-engine-row|class-spell-not-imported)$/) p="R2"
    else if(m~/^(drone-values-not-on-the-import|feat-target-not-resolved|feat-target-only-codex-holds|feat-only-codex-holds|spell-only-codex-holds)$/ || m~/-(ability-names|bulk-and-credits)$/) p="R3"
    else if(m~/^(casting-total-unattributed|casting-no-engine-row|psionic-manifesting-numbers|per-spell-numbers-no-engine-row)$/) p="R5"
    else if(m~/^(class-speed-bonus|armour-or-load-slows-speed|item-granted-skill-ranks)$/) p="R6"
    else p="UNASSIGNED"
    if(P!=""){ if(p==P) print; next }
    n[p]++; t++}
   END{if(P=="") {for(k in n) print k"\t"n[k]; print "total\t"t}}
   ```

   `awk -f $E/part.awk $D0` -> R1 39, R2 140, R3 84, R4 35, R5 16, R6 14, R7 108, total 436, and no `UNASSIGNED`.
   At the start, `LEFT48 R<n>` prints the same number as `ROWS R<n>` for each packet.

   **What a ruled row needs (every packet).** A row may be ruled only where the printed rule shows that the oracle departs
   from it (STC-47 D-41; §7.11 answer 1). It is a line in `scripts/oracle_harness/pcg_import_parity/explained.tsv` (import)
   or `explained_desktop.tsv` (sheet). Its decision column cites `Q-E1.7-<n>`, `Q-5c`, or `answer 1, decisions.md §7.11
   (<book> <rule>)`, with the rule text quoted. Then `python3 -I scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check`
   exits 0, and the citation awk
   `awk -F'\t' 'FNR>1 && ($6=="" || $6 !~ /(Q-[A-Z0-9.-]+|answer [0-9]+)/)' scripts/oracle_harness/pcg_import_parity/explained*.tsv | awk 'END{print NR}'`
   prints 0. No row is ruled only to close a card (§7.13). Where the oracle is right, the row is engine work.

   **Acceptance form (every row packet).** `test "$(LEFT48 R<n>)" = 0 && echo R<n>_OK`, after the run that re-pins the
   lists. Ruled rows leave the lists, so they count as closed. The two comparison tests pass with the oracle present. The
   full suite is green at one head.
   **Does not cover:** a new row that a packet's change adds in another packet's mechanism, because `$D0` is frozen.
   The integration run's fate join (new rows against `$D0`) catches it.

   #### R1: weapon and armour numbers in the engine (39 rows)

   - **Mechanisms (`MECH R1`):** weapon-attack-total 21 (marksman 8, kineticist 6, ninja 4, pf_Paladin 2, shifter 1),
     weapon-damage-ability 6, armour-or-shield-bonus-of-an-item 3, natural-armour-bonus 3, thrown-weapon-line 2,
     weapon-with-no-codex-row 2 (alchemist splash: Throw Anything), the pf_Rogue Disable Device pair 2 (Codex 2 lower:
     masterwork tools). It also holds the Power Attack on the pf_Paladin heavy flail line and Weapon Finesse on the ninja's
     two-weapon line.
   - **Owner files:** `src/rules_core/pilot_compute_corpus.rs`, `src/rules_core/pilot_compute/damage_total.rs`,
     `src/rules_core/equipment_effects.rs`, `src/rules_core/pilot_compute/combat.rs`,
     `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`.
   - **Size, tier:** M, opus.
   - **Ruled rows:** candidates are the splash Throw Anything rows and the composite bow Strength rating, if the rule text
     shows the oracle departs.
   - **Acceptance:** `test "$(LEFT48 R1)" = 0 && echo R1_OK`.

   #### R2: converter grants, gear weights and the load that follows them (140 rows)

   - **Mechanisms (`MECH R2`):** special-ability-no-engine-row 53 (resistances, Skilled, trapfinding, rage, bonus feats;
     21 builds), gear-weight-not-read 34 (the non-SF builds; `.COPY=` EQMOD loss), load-and-carried-weight-no-engine-row 32
     (follows gear weights), oracle's load rows 16 (armour-check-penalty 7, skill-parts 7, armour-and-shield-lines 2: its
     sheet load is Light against Medium because of gear weight), class-granted-bonus-feats 3, class-spell-not-imported 2.
   - **Owner files:** `crates/codex-ingest/src/pcgen_import/{convert.rs,ir_converter.rs,sheet_rule/**}` and one
     regeneration of `data/sheet_rules/**`; `crates/codex-ingest/src/lst_parser/**` and `data/corpus/**` (needs a lead
     grant for the corpus write, through its generator only).
   - **Size, tier:** M-L, opus.
   - **Ruled rows:** none expected. These are import or data gaps.
   - **Acceptance:** `test "$(LEFT48 R2)" = 0 && echo R2_OK`. Also `gen_settled_corpus --check` and
     `rules_tables_package --check` exit 0.

   #### R3: the importer: drone, feat and spell choices, SF names (84 rows)

   - **Mechanisms (`MECH R3`):** drone-values-not-on-the-import 59 (sf_mechanic_drone: every drone value is absent on the
     Codex side), spell-only-codex-holds 6, feat-only-codex-holds 5, feat-target-not-resolved 4,
     feat-target-only-codex-holds 3, SF ability names 5, SF bulk and credits 2.
   - **Owner files:** `crates/codex-ingest/src/pcg_import/**`, and the print path for the drone if it needs one.
   - **Size, tier:** L, opus. Long pole two.
   - **Ruled rows:** the drone's 59 need an engine feature (STC-47 §7.11 Q3) or an operator ruling. A lead may not rule them.
   - **Acceptance:** `test "$(LEFT48 R3)" = 0 && echo R3_OK`.

   #### R4: the comparison's readers (35 rows)

   - **Mechanisms (`MECH R4`):** gear-weight-not-read 23 (sf_mechanic 19, sf_soldier 4: no bulk read on the Codex side),
     weapon-with-no-codex-row 8 (skald's shifter claw line is absent on the Codex side), the Perception pair 4 (cryptic
     and gunslinger, Codex 3 higher: Falcon's Aim, which the oracle omits; check it against Q-E1.7-9).
   - **Owner files:** `crates/codex-ingest/tests/pcg_import_parity.rs`,
     `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `scripts/oracle_harness/pcg_import_parity/**`.
   - **Size, tier:** S-M, sonnet.
   - **Ruled rows:** the Perception pair, if Q-E1.7-9's rule covers it (cite `Q-E1.7-9`).
   - **Acceptance:** `test "$(LEFT48 R4)" = 0 && echo R4_OK`.

   #### R5: casting numbers (16 rows)

   - **Mechanisms (`MECH R5`):** per-spell-numbers-no-engine-row 7 (pf_Paladin prepared times 2, psion Detect Psionics 2,
     unchained_summoner SLA 3), casting-total-unattributed 6 (hunter known 5, vitalist level 0 known 1),
     casting-no-engine-row 2, psionic-manifesting-numbers 1.
   - **Owner files:** `src/rules_core/pilot_compute/class_casting_tables.rs`,
     `src/rules_core/pilot_compute/class_hunter_cavalier_swashbuckler.rs`,
     `src/rules_core/pilot_compute/spellcasting/spell_use.rs`, `apps/desktop/src/characterHub/spellDialogModel.ts`.
   - **Size, tier:** S-M, opus. R9's R4-5 also writes `spell_use.rs`, so it runs after R5 in the same lane.
   - **Ruled rows:** vitalist level 0 is a D-41 candidate once the rule text is read.
   - **Acceptance:** `test "$(LEFT48 R5)" = 0 && echo R5_OK`.

   #### R6: the hub's speed and skill rows (14 rows)

   - **Mechanisms (`MECH R6`):** skill-parts-no-engine-row 9 (bard and skald Knowledge parts 8, pf_Rogue Knowledge
     Geography rank 12/1, from the headband), class-speed-bonus 3, armour-or-load-slows-speed 1,
     item-granted-skill-ranks 1.
   - **Owner files:** `apps/desktop/src-tauri/src/character_hub.rs` (`land_speed_row`, the Knowledge reader),
     `apps/desktop/src-tauri/src/character_custom.rs`.
   - **Size, tier:** S, opus. R9's R4-10 also writes `character_hub.rs`, so it runs after R6 in the same lane.
   - **Ruled rows:** none expected.
   - **Acceptance:** `test "$(LEFT48 R6)" = 0 && echo R6_OK`.

   #### R7: the creature race on the sheet (108 rows; starts after R1 and R2)

   - **Mechanisms (`MECH R7`):** creature-race-not-on-the-sheet 100 (all on pf_goldielocks: abilities, natural attack
     lines, senses, DR, fly speed, the Colossal load, and the scores, saves and skills that follow from them),
     natural-attack-as-a-gear-line 8.
   - **Owner files:** the creature-race path under `src/rules_core/pilot_compute/`, and the HD band in
     `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`. That file is R2's, so R7 takes it after R2 merges.
   - **Size, tier:** L, opus. Long pole one.
   - **Ruled rows:** none. This is an engine feature (STC-47 §7.11 Q3), unless the operator rules otherwise.
   - **Acceptance:** `test "$(LEFT48 R7)" = 0 && echo R7_OK`.

   #### R8: the 61 names of ruling D-51 (same record name in two books)

   STC-47 D-51 narrowed D-49 to feats: newest printing wins, which moves 1 number (Aquatic Combatant, +2 Swim). The other
   61 names keep today's order, the core book first and then the first book by folder name. Each of them changes a number
   when the newest printing wins. The list is `docs/stc/stc-47-pcgen-import/artifacts/tail/d51-names.tsv` (the repo copy of the batch-4 list)
   (4 header lines and 62 rows of kind, name, book today, newest book; the variant-book lines are left out). The card
   first copies it into `$E/d51-names.tsv`.

   - **Count by kind** (`awk -F'\t' 'NF==4 && $1!="feat"{n[$1]++} END{for(k in n)print k, n[k]}' <list>`): equipment 22,
     ability 15, monster 9, companion 6, class_feature 3, race_trait 3, internal_flag 1, skill 1, trait 1. **Total 61**
     (`awk -F'\t' 'NF==4 && $1!="feat"' <list> | awk 'END{print NR}'`).
   - **Owner files:** `src/rules_core/sheet_rule.rs` (`SheetRulePackage::find`), its twin
     `src/rules_core/pilot_compute/feat_prereqs.rs` (`feat_rule_index`), `src/rules_core/sheet_rule_book_collision_census.rs`
     (the drift test).
   - **Size, tier:** M, opus, after a lead ruling per kind: newest printing wins, or today's order kept with a reason.
   - **Ruled names:** a name that keeps today's order needs a line in `$E/d51-names.tsv` with the ruling and the rule
     or printing it rests on.
   - **Acceptance:** every one of the 61 lines has a ruling
     (`awk -F'\t' 'NR>1 && $5==""' $E/d51-names.tsv | awk 'END{print NR}'` -> 0). `every_skill_bonus_feat_is_counted` and
     the collision census test pass, and every count the ruling moves is re-pinned with its command.

   #### R9: review-4 findings still open (R4-5, R4-10, R4-11, R4-12)

   The findings are in STC-47's `artifacts/batch_4/review-run-4.md` §2. R4-1 to R4-4 and R4-6 to R4-9 are fixed on
   `stc47/batch1`.

   | Finding | Severity | What | Owner file | Needs |
   |---|---|---|---|---|
   | R4-5 | medium, plausible | an item spell's DC takes the lowest level on any class list, occult and psionic lists included (`lowest_spell_level`, `spell_use.rs:171`). 4 ruled rows rest on it: `spell.helmoftelepathy.0.detectthoughts.dc` for druid, mesmerist, paladin and psion | `src/rules_core/pilot_compute/spellcasting/spell_use.rs` (after R5) | a lead ruling on which list gives "the spell's level", then a test |
   | R4-10 | low, confirmed | creatures created before `dfb17bea87` keep unadjusted scores. The adjustment is made only at Create (`character_hub.rs:2018`), and nothing migrates it at load time | `apps/desktop/src-tauri/src/character_hub.rs` (after R6) | a load-time migration and an old-save test |
   | R4-11 | low, declared shortcut | an item's `Attack` line reaches ranged lines only (`feat_skill_bonus_sheet_rules.rs:134` `shortcut:`) | `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs` | fold it into the melee lines, with a test |
   | R4-12 | low | a converter test skips every typed `WEAPONPROF=` chain other than Enhancement without a count (`:403-405`) | `crates/codex-ingest/tests/rules_core_equipment_record_via_converter.rs` | a pinned count of the chains it skips |

   - **Size, tier:** S-M, opus. R4-5 needs a lead ruling first.
   - **Acceptance:** `git grep -n "shortcut: an \`Attack\` line here reaches the ranged lines only" src/` prints 0 lines.
     The R4-5 ruling is in this package's decisions, and the 4 helm rows are re-ruled or closed. R4-10's old-save test and
     R4-12's pinned count exist and pass.

   #### R10: what the STC-47 tail and its close-out left

   | Item | What is missing | Owner | Acceptance |
   |---|---|---|---|
   | UI smoke rows `import-errors-section`, `import-report-decline`, `load-restore-starter-characters` (STC-47 E4.4, E4.5, E4.12) | not run: the test guests have no Xvfb (`which Xvfb xvfb-run` printed nothing on test-01), and the door sends every run to a guest. STC-47 E7.1 ran them once on the build box (2026-12-13): the app launched under Xvfb but no UI probe report arrived within 180000 ms, all three `not-run` | guest set-up (operator), or `scripts/run_tests.sh` routing ui-smoke to a box with Xvfb | `RUN_DESKTOP_AGENT=<agent> node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline,load-restore-starter-characters` from `apps/desktop` passes |
   | The imported seventh starter does not seed in a fresh data root (found by STC-47 E7.1's smoke run, 2026-12-13) | the launch log reads `Failed to seed default character: ... did not compute` with three gear modifier warnings (a material and two weapon special abilities "not offered" on their base items); the fresh root held 6 characters, not 7. The cargo `starter_seed` tests passed in STC-47 run 5; why the launched app differs was not traced | `apps/desktop/src-tauri/src/character_hub.rs` (the imported starter) and the modifier offer lists | a fresh data root holds 7 characters at launch; the row `load-restore-starter-characters` passes |
   | Local sample reads (STC-47 E4.4 `pcg_sample_dir_import::every`, E4.6's 38 samples, E4.7's potion names) | not run: no sample folder on the box (`CODEX_SAMPLE_DIR` unset) | operator supplies the folder | `CODEX_SAMPLE_DIR=<dir> python3 -I scripts/pcg_line_census.py --check` exits 0 with `sample_files=38`; the cargo sample test passes |
   | `scripts/reclaim.sh` does not scan `~/cargo-target` | a dry run on test-01 would free 1.3KB while 53G sat in build folders of merged trees (retro `disk-full`, 2 events) | `scripts/reclaim.sh` + its selftest | a reclaim selftest case lists a build folder of a merged tree |
   | The door's lock limit (14400 s) is shorter than a full run (20521 s, run 5) | retro `door-lock-limit-shorter-than-full-run` | `scripts/run_tests.sh` | the limit covers a full run, or a full run renews its lock; a test in `scripts/tests/test_run_tests.py` |
   | A slow stage run through the door writes its per-test log to the guest's `/tmp` | the failing tests could be read only on that guest (retro incident, STC-47 `artifacts/tail/merge-run-5.md`) | `scripts/verify.sh` (slow stage) | the stage log names each failed test |
   | A label shadows a slug in the feat prerequisite index | 6 variant-book feat names: the gate of the real feat is never checked. A `shortcut:` line skips them in the new test (STC-47 `artifacts/tail/merge-run-5.md` §4) | `src/rules_core/pilot_compute/feat_prereqs.rs` (R8's file: run after R8 or inside it) | the `shortcut:` line is gone; the Fighter catalog count is re-pinned with its command |
   | 21 names where the variant feat wins over the original (packet B notDone, STC-47 `artifacts/tail/merge-run-5.md` §4) | a lead ruling | `src/rules_core/sheet_rule.rs` (R8's file) | ruled in `$E/d51-names.tsv` or a sibling list |
   | Not checked in STC-47 | whether the operator-file test and the oracle pilot parity tests compared or skipped on the guest; `verify.sh --release` | none (runs) | the test log shows a compare line; `--release` passes |
   | `verify.sh --release` leaves its own tree dirty, so the next release check refuses (found by STC-47 E7.1, 2026-12-13); the STC-47 release check passed 40 stages, 0 failed, and was stopped in its slow stage by the operator (STC-47 decisions §7.16) | the fix: at its end verify.sh calls `emit_retro_event`, which runs `$SCRIPT_DIR/retro.py`; in a release check SCRIPT_DIR is the release tree, so the event lands in its `docs/retro/events/<actor>.jsonl`. In the `--release` branch, before `exec bash "$RELEASE_TREE/scripts/verify.sh"`, send the event to the caller's tree (an events-dir variable for retro.py, added if it has none). One-off cleanup (operator only): copy the event line into `docs/retro/events/stc46-e7.1.jsonl` on a branch, then `git -C .worktrees/release-check checkout -- docs/retro/events/stc46-e7.1.jsonl` | `scripts/verify.sh`, `scripts/retro.py` | a release-check selftest runs the release branch on a temp repo with retro on and finds `git -C <release tree> status --porcelain` empty; then a full `bash scripts/verify.sh --release` passes |

   - **Size, tier:** S, sonnet for the scripts. The rulings go to the lead and the operator.

   #### R11: the tail review's findings (T-1 to T-6)

   The findings are in STC-47's `artifacts/tail/review-run-5.md` §2 (read-only review of `stc47/batch1` at `3dc9117b4c`).
   STC-47 decisions §7.14 and §7.15 move all six here; T-1 is high and goes first. R11 may start with R1 to R6.

   | Finding | Severity | What | file:line (at `3dc9117b4c`) | Scenario | Owner file |
   |---|---|---|---|---|---|
   | T-1 | high, confirmed by code reading | a mutation's response still computes the Armor Class from the second load, and the sheet shows it: the load is held only in `load_saved_character_and_weapon_copies_at_root` and `recompute_character_at_root`; every mutation command computes its snapshot with nothing held, so `carried_load` weighs with no sizes, pieces, weight overrides, containers or created items | `pf1_adapter.rs:1156` (`mutate_saved_character_gated_at_root`), `pilot_compute_corpus.rs:612`, `:1149-1155`; the AC tile `CharacterSheet.tsx:3963` | pf_Rogue (Halfling, 36.91 lb against a light limit of 37): open the sheet, AC 27, touch 20. Add a skill rank: the AC tile shows 24 while touch, flat-footed and the skills stay at the light load. Same shape, not traced to a screen: the create, clone and import responses (`character_hub.rs:2357, 2454, 9182`) and the draft preview's load (`:2284`) | `apps/desktop/src-tauri/src/pf1_adapter.rs` (hold `sheet_load_at_root` inside the mutation, or return the reloaded snapshot), `apps/desktop/src-tauri/src/character_hub.rs`; a test of a mutation's AC under a near-limit load |
   | T-2 | medium, confirmed by code reading | the CMD row's own words state a class bonus its number does not hold, for the named armour R4-3 fixed: the headless path calls `worn_defense(input, None, encumbered)` and never gets the corpus fallback, the record's own mithral EQMOD or the base item; the corpus value replaces the headless value but the headless detail is kept | `src/rules_core/pilot_compute/combat.rs:1261`, `:1568-1585`; `pf1_adapter.rs:1005-1030` | Brawler 18 in Dwarven Plate: the words say +4 beside a value without it. Swashbuckler 14 in a mithral-by-EQMOD breastplate: the words leave out Nimble +3 and state a total 3 lower than the value. The twin tests (`class_shared_core.rs:4692`, `:4786`) pass `None` on both sides | `src/rules_core/pilot_compute/combat.rs` (pass the corpus, or read the corpus path's `WornDefense`) |
   | T-3 | medium, plausible, needs a ruling | Feral Combat Training now resolves to a later publisher's different feat: `find("feat", "feral_combat_training")` moved from `ultimate_combat` (2011-01) to `ultimate_psionics` (2013-12); the benefit text differs and the newer record has none of the older one's `granted_by` entries | `src/rules_core/sheet_rule.rs:969-1007` (`BOOK_SOURCE_DATES`), `:1392-1404` (`find`) | a first-party character holding the feat prints the other publisher's benefit line; no test pins the text. Whether a bonus-feat pick reads the resolved record's `granted_by` was not traced | `src/rules_core/sheet_rule.rs` (R8's file: inside R8 or after it) |
   | T-4 | low, confirmed | the onboarding checker's race places now key off our own output: it drops `race` from the oracle's kinds when `data/corpus/<book>/race` is absent (ruling D-52), so a book whose conversion wrote no race records is not faulted | `scripts/book_onboarding_check.py:202-203`; `scripts/tests/test_book_onboarding_check.py:127` | a book whose race records the oracle lists but whose conversion wrote none passes `race_corpus_books` | `scripts/book_onboarding_check.py` and its test |
   | T-5 | low, confirmed | Recompute can now write the sets file: `sheet_load_at_root` calls `equipment_sets_at_root`, which saves a Default set for a save that has none; `recompute_character_at_root`'s doc says it never mutates | `apps/desktop/src-tauri/src/character_hub.rs:3146-3156`, `:6751-6753` | an old save opened by Recompute before any load gets a sets file written; no number changes | `apps/desktop/src-tauri/src/character_hub.rs` (after R6 and R9's R4-10 in the same lane) |
   | T-6 | low, plausible | barding worn by the character now reads as armour: the new fallback reads a record's base item for any record lacking `Armor`/`Shield`, and barding records carry `['Barding', 'Mount']` | `src/rules_core/pilot_compute/class_shared_core.rs:1807-1850`; `src/saved_character/equipment_sets.rs:423-431` | a character who marks barding worn loses Brawler AC Bonus and the speed row slows; not checked whether the slot rules or the import allow it | `src/rules_core/pilot_compute/class_shared_core.rs` |

   - **Size, tier:** M, opus. T-1 first; T-3 needs a lead ruling (with R8's).
   - **Acceptance:** T-1 has a test of a mutation response's Armor Class under a near-limit load that fails before the
     fix and passes after; T-2 has a twin test that passes the corpus on the corpus side; T-3 is ruled in
     `$E/d51-names.tsv` or a sibling list; T-4, T-5 and T-6 each have a test or a recorded ruling. The full suite is green
     at one head.

5. **Monster classes, kit classes and racial-hit-dice races past the first three.** Filed on 2026-12-13 by STC-47
   card E7.1 (STC-47 `forward-scope-register.md` F-3; `scope-draft.md §5`). Operator scope of 2026-12-06: "Keep the
   first 3 in 47"; the rest go to a later package, sized by STC-47 card E0.1's count. STC-47 made Guardian Naga,
   Spirit Naga and Sorcerer/Cleric (Arcane) playable (its Epic E5). The count, from the pinned PCGen data
   (`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet | grep ^export)"; python3 -I scripts/oracle_harness/monster_class_census.py --check --tsv docs/stc/stc-47-pcgen-import/artifacts/epic_0/monster-kit-classes.tsv`,
   exit 0 on 2026-12-13), one row per (kind, name):

   | Denominator | monster-typed classes | kit-granted classes | races with racial hit dice | either | of them the first three |
   |---|---|---|---|---|---|
   | all of `pathfinder/` | 54 | 20 | 1869 | 1939 rows (1928 names) | 2 (the third, Sorcerer/Cleric (Arcane), is hidden and in none of the three flags) |
   | first-party folder only | 43 | 20 | 1809 | 1868 rows (1859 names) | 2 |

   So 1937 rows past the first three in all of `pathfinder/`, 1866 in the first-party folder (either minus the 2).
   Most are races that carry `MONSTERCLASS` (racial hit dice); the classes a player picks are the 54 monster-typed
   and 20 kit-granted ones. The census does not cover: classes outside `pathfinder/`, a class granted by a `.pcc` or
   a race `ADD:` token, a `TYPE:` set only through `.MOD`, names that differ only by case or spacing (STC-47 E0.1,
   "Does not cover"). Operator ruling of 2026-12-05 stands: characters can play monster classes, not a priority.
