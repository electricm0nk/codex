# STC-47 plan after the scan: generic fixes first, one full test run for all causes

Planner pass, 2026-12-10, on `tranche-47` @ `701af6547e`. Read-only: nothing compiled, nothing run but awk, git read commands and one python read. Rulings applied: decisions.md §7.10 (a) generic fixes by data first, (b) every cause fix proven by its own unit tests, then ONE full suite run, then re-evaluate.

Shorthand for every command below (run from the tree root):

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
S=/home/ubuntu/cargo-target/stc47-handoff/scan
P=$S/plan-class.tsv     # one row per mechanism: rows, scan class, plan class, fix, packet (written by this pass)
```

## 1. Verdict

| Class | Mechanisms | Rows |
|---|---|---|
| GENERIC (one shared mechanism closes many causes) | 33 | 9179 |
| DATA (converter, build script, ledger or record) | 17 | 749 |
| HAND code | 16 | 356 |
| RULING needed | 2 | 10 |
| DONE (built, on a branch, not merged) | 1 | 4 |

Command: `awk -F'\t' 'NR>1{c[$5]++;r[$5]+=$3} END{for(k in c)print k,c[k],r[k]}' $P` (69 mechanisms, 10298 rows; `awk 'END{print NR-1}' $D` prints 10298).

Three things the table does not say:

- **The GENERIC figure is an upper bound.** 9687 of 10298 rows have `absent` on the Codex side (`awk -F'\t' 'NR>1&&$4=="absent"{n++} END{print n}' $D`). A new row closes a difference only when its value equals PCGen's. How many will be equal is unknown until the one run. One bound I can state: 206 skill totals differ today on files that import (`awk -F'\t' 'NR>1 && $2 ~ /^skill\.[^.]+$/{n++; if($5~/refused/)r++} END{print n-r}' $D`), so up to 206 new `skill.*.misc` rows will read as differences until their root causes close.
- **I moved 6 mechanisms from the scan's class** (`awk -F'\t' 'NR>1&&$4!=$5{print $1,$3,$4"->"$5}' $P`). The three build-script causes (90 rows) are test-set data, not a shared engine mechanism. `racial-spell-not-imported` (22) is the same comparison predicate as `item-spell-not-imported`. `domain-slot-counted-apart` (2) is a ledger row. `casting-row-read-value-differs` (18) has no uniform cause, so it is HAND until attributed.
- **68 rows in 9 mechanisms have no established cause** (`awk -F'\t' '$7=="T"{c++;r+=$3} END{print c,r}' $P`). They wait for the one run's dump (`PCG_PARITY_OUT`), which attributes all of them at once.

## 2. The generic fixes, ranked by rows

Rows per fix: `awk -F'\t' 'NR>1{c[$6]++;r[$6]+=$3} END{for(k in c)print k,c[k],r[k]}' $P | sort`.

### What I checked by reading the code, and what I did not

| # | Claim | Checked | Result |
|---|---|---|---|
| 1 | The hub already holds every skill part | `character_hub.rs:3525-3630` | True for ranks, ability and armour check. Misc is **not** one term: it is class +3, feats, size, Skill Focus and the trait row. Climb, Intimidate and Swim take the engine total with no terms. So misc must be `total - ranks - ability` (PCGen's own definition). |
| 2 | New Codex rows add no rows | `pcg_import_parity_desktop.rs` doc and `codex_view` | True on the sheet list: 0 sheet rows have PCGen `absent` (`awk -F'\t' '$6=="sheet"&&$3=="absent"{n++} END{print n+0}' $D`). False on the import list: 63 rows have PCGen `absent`, so gear weights on Codex-only lines can add rows. |
| 3 | Weapon rows keyed by the copy close 709 rows | `pilot_compute_corpus.rs:852-857` | The row id is the record key and a second row of the same id is dropped. True. **But** the copy's name is not in the engine's input: `CopyFacts.name` lives in `saved_character::equipment_sets`, and `EquipmentSelection` holds only `item_id` and `applied_modifiers`. The engine cannot name the copy without a new input. The ids and the words "with the equipped" are read by `weaponsTabModel.ts`, `print/blocks/gear.rs`, `print_pf_blocks.rs` and the hub. |
| 4 | Encumbrance is already computed | `EncumbranceDto` (`character_hub.rs:321`), `map.rs:450` | True. The import also reads each `EQUIPNAME` line's `WT`. Converting `WT` in the interpreter is not needed for these rows; I cut it. |
| 5 | One typed fold over held lines exists for Pack A | `feat_skill_bonus_sheet_rules.rs:113-155` | It exists, for skill targets and three kinds only. The Pack B fold (`sf_defense.rs:328`) hard-codes Pack B stacking. Widening is real work, and **double counting against hand code is not checked** (see F6). |
| 6 | Special abilities need a new generated grant table | `sheet_rule.rs:2476 held_set`, `:2967 render_sheet`; `data/sheet_rules/core_rulebook/class_feature/rogue_evasion.json` | **Refuted.** The held-set fixpoint already follows `granted_by` (class, race, rule). The record has label `Evasion`, pool `special_ability`, and the load response already carries `sheet_lines`. A second grant table would be a twin of the held set. |
| 7 | Casting rows need Pack A `CAST`/`KNOWN` converted | awk on the 220 rows | **Refuted for 174 of 220**: those are DC, class level, concentration and caster level, which need the casting stat and no table (`awk -F'\t' '$5=="casting-no-engine-row"{n=split($2,a,".");if(a[n]=="per_day"||a[n]=="known")t++; else o++} END{print o,t}' $D` prints 174 46). The 46 per-day and known rows are sorcerer, bard, hunter, witch, skald, oracle, wizard. I did not find why they read absent. |
| 8 | `class_granted_feats` is a hand list of 3 | `feat_pillars.rs:31-45` | True. |
| 9 | The 4 planetouched builds hold no subrace | awk over the 4 `.pcg` files | True: 0 lines each. PCGen's side is the wrong side. |
| 10 | Item-kept-not-carried is a placement fault | `map.rs:418-470` | True: `EQUIPSET` is matched by folded name, `KEY` or base item only. |
| 11 | The 4 unmerged branches merge | `git merge-tree --write-tree` on each pair | 2 pairs conflict: e4.7 x e5.1 in 72 generated `data/sheet_rules` files; e4.13n2 x e4.2 in the rendered `ui-smoke-inventory.md`. `character_hub.rs` merges clean in every pair. |
| 12 | A converter change is a small diff | `convert.rs:21`, record `provenance.converter_version` | **False.** Every record carries the converter version, so one version bump rewrites all 51237 rule files (`find data/sheet_rules -name '*.json' -not -path '*/_*' \| awk 'END{print NR}'`). e5.1 already bumps 0.15.0 to 0.16.0. All converter work must be one packet with one regeneration. |

Not checked: every value-equal count; double counting in F6; where a shield's damage die comes from; the cause of the 46 per-day/known rows; whether the import maps traits; whether the 4 branches are green; the oracle checkout (`fetch-pcgen-oracle.sh --check` not run; packets B1 and E need it).

### F1. Part rows (6 mechanisms, 5595 rows)
- **Build:** where a total is assembled, emit each part as its own row. Skill: ranks, ability modifier, misc (`total - ranks - ability`), armour-check flag. Saves, attack and initiative: misc. AC: base and dodge. Character: level, spell resistance, armour check, max Dex, spell failure. Per worn armour or shield line: total AC, check penalty, max Dex, spell failure. Per weapon line: base damage, category, multiplier. The comparison reads them through one id table, not one arm per cause.
- **Closes:** skill-parts (4268), total-parts (522), level-and-spell-resistance (116), armour-and-shield-lines (536), weapon-line-parts (147), dodge-in-misc (6).
- **Files:** `character_hub.rs`, `src/rules_core/pilot_compute/combat.rs` (dodge part, 7 to 8 AC parts), `skills_and_saves.rs`, `damage_total.rs`, `print/blocks/skills.rs` (read the rows; delete `skills_breakdown`'s own sums), `pcg_import_parity_desktop.rs`.
- **Unit tests:** hub: a fighter with ranks and armour gets four part rows per skill and `ranks + ability + misc == total` for every skill row. Engine: Dodge feat gives dodge 1, misc 0.
- **Risk:** low code risk. The AC box moves from 7 to 8 parts, so render-hash pins move.
- **Does not cover:** a part whose total is wrong today (up to 206 skill misc rows, above); the armour check penalty value (112 rows, own cause); armour and shield line names that do not match PCGen's (same naming problem as F3).

### F2. Encumbrance read (2 mechanisms, 1305 rows)
- **Build:** the desktop comparison reads `corpus_derived.encumbrance` (weight, band, three limits). The import comparison adds `<line>.weight` from `compute_encumbrance(...).per_item`.
- **Closes:** load-and-carried-weight (290), gear-weight-not-read (1015).
- **Files:** `pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`. No engine or hub edit.
- **Unit tests:** one test per comparison file on a fixed character: the view holds `carried.weight` and one gear line's weight.
- **Risk:** low. It is the cheapest fix per row.
- **Does not cover:** an item with no record weighs 0; items kept Not Carried (120 rows, packet D) shift weights; Codex-only gear lines add import rows (the scout's estimate is about 35; not derived here).

### F3. One weapon line per held copy (4 mechanisms, 925 rows)
- **Build:** weapon rows are made per copy, not per record, and the dedupe goes. The row carries the copy's name. Shields that state a damage die and carried weapons get lines.
- **Closes:** weapon-row-names-the-base-weapon (709, which is 89 weapon lines), shield-as-a-weapon-line (147), second-copy (39), weapon-with-no-codex-row (30).
- **Files:** `pilot_compute_corpus.rs`, `damage_total.rs`, `feat_pillar_and_pool_aggregation.rs`, then the readers: `character_hub.rs` (`push_weapon_*`), `weaponsTabModel.ts`, `print/blocks/gear.rs`, `print_pf_blocks.rs`, `pcg_import_parity_desktop.rs`.
- **Unit tests:** two daggers, one cold iron: two attack rows with different names. A keen rapier beside a plain one: two threat rows. A heavy shield: one bash line.
- **Risk:** the highest of the nine. It changes ids that the screen and the print read. Design choice for the packet: pass copy names into the engine, or keep ids per copy ordinal and let the hub name them (my recommendation: the second; it adds no engine input).
- **Does not cover:** it moves 709 rows from absent to compared; each then closes only if attack, damage and crit agree. 14 of the 30 no-row lines also need packet D (acid and alchemist's fire are kept Not Carried). Thrown and splash Strength is question 1.

### F5. Held records as rows (7 mechanisms, 673 rows)
- **Build:** (a) the comparison reads `sheet_lines` labels of pool `special_ability` as `ability.<name>`; (b) senses and DR lines of held and worn records become engine rows; (c) feats granted by a held record (class level line, worn item) show as granted feat lines; (d) the converter resolves `FEAT|Name(Target)` grants.
- **Closes:** special-ability (431, 215 names), bonus feats (102), proficiency feats (41), feat-target-not-resolved (73), vision (6 + 16), DR (4).
- **Files:** (a) `pcg_import_parity_desktop.rs` only; (b, c) `resistances.rs`, `feat_pillars.rs`, `class_shared_core.rs`; (d) `sheet_rule/closure.rs` or `convert.rs`.
- **Unit tests:** rogue 2 holds a line labelled Evasion; a character wearing the night goggles has darkvision 60; a ranger 3 shows Endurance as granted.
- **Risk:** medium. PCGen's `SA` name and the record's label may differ in form; I did not count how many of the 215 names match.
- **Does not cover:** 166 of the feat rows are one item's Improved Critical (`awk -F'\t' '($5=="class-granted-bonus-feats"||$5=="feat-target-not-resolved")&&$2~/improvedcritical/{n++} END{print n}' $D`); question 2 decides them. Bookkeeping names PCGen prints (`bonusfeat` 21 rows, `skilled` 23) may have no visible record.

### F4. Casting rows from one emitter (5 mechanisms, 631 rows)
- **Build:** one engine function for every held casting class: class level, caster level, concentration, save DC per level, from the class's casting stat. One per-spell emitter for held spell lines (class, racial, worn item): caster level, DC, uses. The converter keeps `SPELLSTAT` as data and lowers Pack A `CAST`/`KNOWN` as it does for Pack B.
- **Closes:** casting-no-engine-row (220), per-spell numbers (106), psionic (111), racial spell-likes (73), item spells (121).
- **Files:** `class_casting_tables.rs`, `spellcasting.rs`, `class_occult_and_psionic.rs`; converter `convert.rs:692-760, 2065-2076`.
- **Unit tests:** a cleric 5 with Wis 16: DC row per level, concentration 8. **A proof test, not a swap:** the converted `CAST`/`KNOWN` table equals the hand table for every class that has both. Do not retire the hand tables in this batch.
- **Risk:** medium-high if the hand tables are retired; low if not.
- **Does not cover:** the 46 per-day/known rows of unknown cause; 9 psionic per-day rows hold power points, not slots; bonus spells and school slots.

### F7. Build script and one re-export (3 mechanisms, 90 rows; DATA)
- **Build:** `make_build_characters.py` writes the race's default subrace and every feat's choice; re-export the affected builds with the pinned PCGen.
- **Closes:** planetouched ability modifiers (71) and skill bonus (6), feat-only-codex-holds (13). The druid's 2 rows ride along.
- **Risk:** every row of a re-exported build may move. Where a build names no choice, picking one is test-set content.

### F6. Typed fold over held lines (8 mechanisms, 69 rows)
- **Build:** widen the existing skill fold to every held line kind and to the save, AC (by bonus type), CMD, speed, hit point and ability-score targets.
- **Closes:** worn-item skill (25), CMD (13), AC misc (10), dragon disciple (9), AC unattributed (5), antipaladin (3), class speed (3), psionic body (1). Two converter gaps feed it (Fast Movement and Psionic Body convert to text).
- **Risk:** **high for its size.** Hand code already sums many of these bonuses. A fold switched on for all targets will count them twice. The packet must build the fold as "lines no hand code claims", with a test that the totals of the census fixture classes do not move.
- **Does not cover:** the shifter +4, skald +2, wilder dodge and dread Stealth, whose sources nobody found.
- **Verdict:** worth building as a mechanism (it is the path for every later cause of this shape), but it is 69 rows. If time is short, it is the first to drop.

### F9 and F8. Comparison predicate and ruled rows (8 mechanisms, 64 rows)
- **F9:** a spell in a granted book (an item's, the race's) is granted, not chosen: 32 + 22 rows. `pcg_import_parity.rs:249-254`.
- **F8:** one script joins the ruling mechanisms to the table and writes the ruled ledger rows: 10 rows. It runs at integration, after the values settle.

## 3. Batch plan under ruling (b)

Rows per packet: `awk -F'\t' 'NR>1{c[$7]++;r[$7]+=$3} END{for(k in c)print k,c[k],r[k]}' $P | sort`.

**Rules for every packet.** Own worktree and own `CARGO_TARGET_DIR` (not under `/tmp`); at most 3 packets run cargo at once. Proof is the packet's named unit tests plus a build of the crates it touches. No comparison test, no `verify.sh`, no fold, no refuter rounds. A packet writes **no rendered or pinned file**: not `test-inventory.*`, `ui-smoke-inventory.md`, `golden_digests.txt`, `verify-baselines.env`, the difference lists, or render-hash pins. It names its new test files and the pins it expects to move in its receipt. Integration writes those files once.

**The row-id contract.** Before dispatch the lead commits one table: PCGen field to engine row id (for example `skill.<s>.rank` from `skill.ranks.<s>`). Emitters and the comparison reader then work in parallel against it.

| Packet | Causes (rows) | Files it alone writes | Unit tests | Tier | Order |
|---|---|---|---|---|---|
| **P0 base** | one-skill-per-specialty (4); the 4 branches | merges only; `src/rules_core/sheet_rule.rs` type additions the others need (new targets) | build both workspaces | sonnet | first |
| **B1 converter** | feat-target-not-resolved (73), item armour bonus (6); data for F4 and F6 | `crates/codex-ingest/src/pcgen_import/sheet_rule/**`, `data/sheet_rules/**`, Pack B rule data | converter tests per token (`SPELLSTAT`, Pack A `CAST`/`KNOWN`, `MOVEADD`, `FEAT\|Name(Target)`, `EQMOD` plus, at-will) ; `sheet_rule_convert --check` | opus | after P0. ONE version bump, ONE regeneration |
| **A1 engine fold and parts** | F6 (69), dodge (6), total-parts (522), vision (22), DR (4), granted feats (143), base-save (24), uncanny dodge (7) | `pilot_compute/combat.rs`, `skills_and_saves.rs`, `class_shared_core.rs`, `feat_skill_bonus_sheet_rules.rs`, `resistances.rs`, `feat_pillars.rs`, `equipment_effects.rs`, `multiclass_fold.rs`, the multiclass tests | as F1, F5, F6 above; no-double-count test | opus | after P0 |
| **A2 weapons** | F3 (925), weapon-line-parts (147), baseline attack (90) | `pilot_compute_corpus.rs`, `damage_total.rs`, `feat_pillar_and_pool_aggregation.rs`, `pilot_view_model.rs`, the adapter files | as F3; baseline attack as an iterative list | opus | after A1 (both need `pilot_compute_corpus.rs`: A1 hands A2 the AC-part call line) |
| **A3 hub, print, screen** | skill-parts (4268), level and SR (116), armour and shield lines (536), armour slows speed (10); readers of A1 and A2 rows; the e4.13n2 Skills panel line | `character_hub.rs`, `print/**`, `apps/desktop/src/characterHub/**` | as F1; print block reads rows and sums nothing | opus | after A2 |
| **C casting** | F4 (631) | `class_casting_tables.rs`, `spellcasting.rs`, `class_occult_and_psionic.rs`, one new per-spell module | as F4 | opus | after P0; parallel with A and B1 |
| **D import** | item-kept-not-carried (120), class-spell-not-imported (30), base attack remap (2), trait record (1) | `crates/codex-ingest/src/pcg_import/**` | a `.pcg` whose `EQUIPSET` uses the output name places the item; unchained monk maps to its class | opus | after P0; parallel |
| **G settled gear data** | armour check penalty (112), natural armour (18) | `ir_converter.rs`, its test, `data/corpus/core_rulebook/_settled/equipment.json`, one map file | the temp-bonus test flipped; masterwork, mithral, darkwood each lessen the penalty | sonnet | after P0 (e4.7 renames these records); parallel |
| **E builds** | F7 (90), druid (2) | `scripts/oracle_harness/make_build_characters.py`, `tests/fixtures/pcg_characters/**` | script test: a chooser feat gets its choice; a planetouched race gets its default | sonnet | parallel; needs the pinned PCGen, local |
| **F comparisons** | F2 (1305), special abilities (431), F9 (54), F8 (10); reads for every new row | both comparison test files, `scripts/oracle_harness/pcg_import_parity/**` | one view test per new read | sonnet, with one opus read of the diff | parallel on the contract; merged last |

Left out of batch 1:
- **T, 9 mechanisms, 68 rows:** cause unknown. Attributed from the one run's dump, fixed in batch 2.
- **Q, 2 mechanisms, 10 rows:** question 1.
- **Batch 2, 2 mechanisms, 442 rows:** the monster file and the drone file (question 3).
- `A3` holds 4930 rows in one 26570-line file (`awk 'END{print NR}' apps/desktop/src-tauri/src/character_hub.rs`). It is the long pole. Nothing else may write that file in the batch.

**The ONE integration step** (lead, opus):
1. Merge in this order: P0, B1, A1, A2, A3, C, D, G, E, F.
2. Write the shared files once: test-inventory rows and render, ui-smoke render, golden digests, slow-tier rows.
3. Build both workspaces. Run both comparison tests once with `PCG_PARITY_OUT` set. Make the difference lists and the difference table again. Run the F8 ledger script.
4. Run the full suite ONCE (`scripts/verify.sh`, full). Attribute every `FAILED` line to its suite.
5. Triage. Each failure is "a pin that moved as meant" or "a defect". Each remaining difference row gets a mechanism. The T rows get causes from the dump. This run **will** be red on moved pins; re-pinning and the next green run belong to batch 2's end, not to a second run now.

## 4. The unmerged branches

Keep and merge all four in P0, in this order: `stc47/e5.1`, `stc47/e4.7`, `stc47/e4.2`, `stc47/e4.13n2`. Rebuilding would throw away 35 commits (`11+13+5+6`, inventory.md §1) to save no conflict work.

- e4.7 x e5.1: 72 generated rule files conflict. Take e5.1's side; B1 regenerates them anyway.
- The two rendered inventories: do not merge by hand; render at integration.
- e5.1 and e4.7 go first because B1, G and D build on their data (converter 0.16.0; records renamed to PCGen's names, which F3 and packet D both need).
- No branch gets its own full regression. The one run covers them. Their greenness is unverified today.
- Delete the residue after P0: `stc47/e0.mc`, `e6.mc`, `e4.13n3` (0 commits ahead) and `stc47/e4.1` (folded as 182b546811; never merge it).

## 5. What in the package must change for ruling (b)

1. **Board (`kanban.md`, `spine.json`):** the 21 open E4.13 cards (`awk -F"|" '$2 ~ /^ E4\.13/{gsub(/ /,"",$5); if($5=="todo")n++} END{print n}' kanban.md`) and their depends-on chains are replaced by the 10 packets above. Mechanisms stay the unit of closure; `plan-class.tsv` maps each to its packet.
2. **Tokens and lanes (workflow-instruction §3, §5):** drop the token locks (`hub`, `data`, `map`, `classcore`, `diff`). File ownership per packet replaces them. The locks cost 760 agent-minutes of waiting (inventory.md §4).
3. **Build stage step 7 (§6):** "one verify at the widest scope" becomes "the packet's named unit tests and a build". No retries with their own verify.
4. **Fold (§6.1):** removed from cards. The difference lists are regenerated once, at integration.
5. **Refuters:** no per-card refute and fix rounds. One review of the merged batch diff before the full run, and one of the triage after it.
6. **Close checks (§6.1):** a packet closes on its unit tests and receipt. "Stale verify" and the per-card difference-count check go. A mechanism closes only at integration, when its rows are gone from the regenerated table.
7. **Receipt schema (§7):** add "pins expected to move" and "new test files"; drop the fold and verify-record fields.
8. **Shared rendered files (§3.3, decisions §8):** written only by the integration step.
9. **Merge checks (§10):** E4.MC and E5.MC become the integration step; one full `verify.sh` per batch, not per epic.
10. **acceptance-and-verification.md and D-11:** state that a batch's one run may be red on moved pins and how triage records them; widen D-11's ruled-row list if question 1 is answered (a).

## 6. Questions for the operator

**Q1. Where PCGen departs from the printed rule (10 rows).** PCGen drops Strength from thrown damage and subtracts it from splash damage (8 rows). PCGen folds domain spells into the class list (2 rows).
- (a) Keep Codex's figures; write them as ruled rows. **Recommended**: Codex follows the rule text, and this matches the earlier domain-slot ruling.
- (b) Match PCGen.

**Q2. A feat a worn item grants (166 rows).** The bracers grant Improved Critical for bows through a hidden ability. PCGen lists it among the feats. The card bars adding it to the character's feats.
- (a) Show it on the sheet as a granted feat line that names the item; the comparison counts it. **Recommended**: the player needs the crit range on paper, and the feat is not added to the chosen feats.
- (b) Do not show it; write 166 ruled rows.
- (c) Show only its effect (the threat range on the weapon line) and rule the feat rows.

**Q3. The refused files (442 rows: the monster character and the drone).** They need the E5.2 to E5.4 chain and the drone import, which write the same files as packets A1, A3, C and D.
- (a) Batch 2, after the first full run. **Recommended**: batch 1 then shows evidence on 9856 rows sooner (`awk -F'\t' '$7!="BATCH2"&&NR>1{r+=$3} END{print r}' $P`), and these rows become a new population once the files import.
- (b) Same batch, as a serial lane after A3 and D. One run covers all, but it starts later.

## What this plan does not prove

- No row is proven closed. Every count is rows whose cause a fix addresses.
- The packet partition is by the files the scan named. Several scan rows say "file not pinned"; a packet that finds it needs another packet's file must stop and ask, not write.
- The F6 double-count risk and the F3 id change are the two places a unit-test-only batch is most likely to break something the unit tests do not see. The one full run is what catches them.
