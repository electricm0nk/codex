# STC-47 generic-fix scan: the interpreter, the generators and the engine row export

Read-only scan of `tranche-47` @ `0463c7cf8c`. No cargo or npm run, so every figure here comes from files on disk. A count that a build would have to confirm is marked **estimate**.
Conventions: `D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv`. Run every command from the tree root. `G=/usr/bin/grep`: the shell's `grep` is a ugrep shim, and in this tree it returned nothing on `src/`. Every grep count below uses `/usr/bin/grep` or awk.

## 1. What the interpreter converts today

`sheet_rule_convert` (`crates/codex-ingest/src/bin/sheet_rule_convert.rs`) runs the pinned PCGen LST closure through `sheet_rule::convert::convert_record`. The token dispatch is `convert_token` (`convert.rs:1996`), and the catch-all `other => Err("unmapped:…")` is at `convert.rs:3378`. It writes `data/sheet_rules/<book>/<kind>/*.json`.

| Figure | Value | Command |
|---|---|---|
| Records / converted / refused | 49450 / 49450 / 0 | `python3 -c "import json;r=json.load(open('data/sheet_rules/_report.json'));print(r['records'],r['converted'],r['refused'])"` |
| Rules written | 75540 | same file, key `rules_written` |
| Variable tables | 6350 | same file, key `var_tables` |
| Degraded records (converted, with a token dropped) | 375, over 56 token types | keys `degraded_records`, `degraded_by_token_type` |
| Kinds | 19 (ability 4337, class 185, class_feature 18043, companion 1696, deity 459, domain 183, equipment 6223, equipment_modifier 1532, feat 2774, language 136, monster 1270, monster_ability 3806, power 421, race 95, race_trait 2561, skill 149, spell 2845, template 2248, trait 487) | `python3 -c "import json;print(json.load(open('data/sheet_rules/_report.json'))['by_kind'])"` |
| Book directories | 38 | `find data/sheet_rules -mindepth 1 -maxdepth 1 -type d ! -name '_*' \| awk 'END{print NR}'` |
| Rule files (books only) | 51237 | `find data/sheet_rules -name '*.json' -not -path '*/_*' \| awk 'END{print NR}'` |
| `_refused.json` entries | 0 | `python3 -c "import json;print(len(json.load(open('data/sheet_rules/_refused.json'))['entries']))"` |
| Defect files / entries | 29 / 10019 | `python3 -c "import json,glob;print(sum(len(json.load(open(f))) for f in glob.glob('data/sheet_rules/_defects/*.json')))"` |
| Largest defect lists | unresolved-references 3663, inline-formula-in-prose 2393, bracket-escape-in-spell-text 1358, undeclared-in-pinned-tree 806, grants-to-unconverted-targets 711 | `len()` of each `_defects/*.json` |
| Top degraded tokens | FORMULA malformed 97, SPELLS (PI-redacted) 78, `var(ENCUMBERANCE)` 25, `var(SKILL.<n>.MISC)` 20, CL-no-owner 16 | `degraded_by_token_type`, sorted |

"Converted" means the record has a rule file. It does **not** mean every tag became a number (see §2).

**Generators (rules_tables).** `git ls-files scripts | /usr/bin/grep -i -E 'rules_tables|gen_|census'` finds one writer: `scripts/rules_tables_package_out.py`. It is fed by `transcribe_monster_tables.py` and `transcribe_companion_tables.py`, and its output is normalised by the `rules_tables_package` bin. Every other hit is a census or check script that reads the data and writes nothing. The equipment tables under `data/rules_tables/*/equipment_*` carry `weight_lbs` (`src/rules_core/rules_catalog/*/equipment_tables.rs`). The PF1 casting tables are hand-transcribed **in Rust** (`src/rules_core/pilot_compute/class_casting_tables.rs`, per class `Row` arrays of `CAST:`/`KNOWN:`). They are not generated.

## 2. What it does not convert, and which of those feed sheet numbers

**Read and dropped as `Metadata`** (`convert.rs:2065-2076`, table `sheet_rule/table.rs`):

`WT, COST, EQMOD, ALTEQMOD, PROFICIENCY, WIELD, SIZE, BASEITEM, BASEQTY, CHARGES, SLOTS, ITEM, MODS, HANDS, KEYSTAT, SPELLSTAT, BONUSSPELLSTAT, KNOWNSPELLS, SPELLLIST, MEMORIZE, SPELLBOOK, SPELLLEVEL, SPELLKNOWN, ACHECK, AC, STAT, DEFINESTAT, ARMORTYPE, ALTTYPE, GROUP, CHANGEPROF (Pack-B only), WEAPONBONUS, ADDSPELLLEVEL, CRMOD, LEVELADJUSTMENT`, plus BONUS sub-targets `EQM, EQMWEAPON, ITEMCOST, SLOTS, FOLLOWERS, MONSKILLPTS` (`convert.rs:2730`).

PF1 `CAST:`/`KNOWN:` class-level columns are converted only for Pack B (`sf_spell_progression`, `convert.rs:715`). For PF1 those numbers live in hand code (§1).

**Converted, but only as prose** (no number an engine can read): equipment `ACCHECK`, `MAXDEX` and `SPELLFAILURE` become `StatBlock` text lines (`convert.rs:2613`). For example, `core_rulebook/equipment/chain_shirt.json` has "Armor check penalty" with the text `-2`.

**Converted as numbers but never applied to an item by the engine**: `equipment_modifier` `BONUS:EQMARMOR` rows. For example, `mithral_armr_lt.json` has `target: {"Other": "armor accheck"}`, value 3, gated by `ItemHas`. No `src/` code reads `Other("armor …")`; `/usr/bin/grep -rn 'armor accheck' src` returns 0 lines. The engine instead applies modifiers through hand code in `equipment_effects::apply_attached_armor_qualities` (`equipment_effects.rs:697`) over the rules_tables records.

Which sheet numbers these feed:

| Sheet number | Tag or record not converted to a number | Where the number comes from today |
|---|---|---|
| Skill parts (ranks, ability, armour check, misc) | none (the parts are computed) | hub `push_skill_total_rows`; parts are folded into the prose of one `skill.total.*` row |
| Armour and shield lines (total AC, ACCHECK, MAXDEX, SPELLFAIL) | ACCHECK/MAXDEX/SPELLFAILURE as prose; EQMOD dropped | rules_tables + `apply_attached_armor_qualities` |
| Weapon lines (base damage, crit mult, category) | PROFICIENCY, WIELD, EQMOD, SIZE dropped | rules_tables `weapon_tables`; engine attack rows |
| Carried weight, gear weight | **WT dropped**, EQMOD weight dropped | `encumbrance::compute_encumbrance` over rules_tables `weight_lbs` |
| Casting numbers | SPELLSTAT, BONUSSPELLSTAT, KNOWNSPELLS, MEMORIZE, PF1 CAST/KNOWN | per-class Rust tables (`class_casting_tables.rs`, `class_sorcerer_wizard.rs`, `class_bard_skald.rs`, …) |
| Special abilities | none (converted: class_feature 18043, race_trait 2561, ability 4337) | held sheet rules reach `LoadSavedCharacterResponse.sheet_lines`; the comparison does not read them |
| Totals by part (save misc, attack misc, init misc, ac.base/dodge) | none | hub and engine compute totals but emit no part rows |

## 3. How an engine number reaches the sheet, and the comparison

Path: `rules_core` computes a `ComputationExplanation` (`id`, `value`, `detail`). `pf1_adapter::resolve_unified_pilot_snapshot` then folds in the corpus rows (`pf1_adapter.rs:804`, `upsert_corpus_aware_combat_explanations` `:994`). `character_hub::load_saved_character_at_root` turns them into `ExplanationDto` and **appends rows of its own** (below). The sheet panels and print blocks then read `explanations`. Other engine numbers travel as typed DTO fields instead of rows: `corpus_derived.encumbrance` (`EncumbranceDto`), `sheet_lines` (held sheet rules), `skill_allocations`, `snapshot.ability_modifiers`.

There are two comparisons:
- `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` (the sheet list, 8765 rows). `codex_view` reads **only** `sheet.explanations` and the ability scores. It maps 24 fixed ids (`ENGINE_ROWS`), `skill.total.*`, `defense.total_save.*`, weapon rows keyed by the name in "with the equipped <name>", casting ids (`casting_field`), and `ability.*` from row id segments. Its own doc (`:41`) says `absent` means either the sheet lacks the value or `codex_view` does not read it yet.
- `crates/codex-ingest/tests/pcg_import_parity.rs` (the import list, 1533 rows). Its `codex_view` emits race, classes, money, feats, spells and gear quantities, and **no weight** (`:39` "no weight is read from the import").

Rows per list: `awk -F'\t' 'NR>1{n[$6]++} END{for(k in n)print n[k],k}' $D` gives sheet 8765 and import 1533, 10298 in total (`awk 'END{print NR-1}' $D`). That differs from the 10993 in the E0.3 scout. I did not reconcile the two.

**Places where hub, adapter or print code re-derives a number instead of rendering an engine row** (twin candidates, decisions §29.2):

| File | Function | What it computes |
|---|---|---|
| `apps/desktop/src-tauri/src/character_hub.rs:3559` | `push_skill_total_rows` (+ `skill_total` :3536, `folded_feat_skill_bonus` :3542, `sheet_skill_ability` :3510) | the whole PF1 skill total: ranks + key ability + class skill +3 + feats + ACP + size + Skill Focus + trait |
| `character_hub.rs:3662` | `max_hit_points_row`, `class_hit_points_total` :3701 | max HP |
| `character_hub.rs:3732` | `land_speed_row`, `land_speed_feet` :3725 | land speed |
| `character_hub.rs:3753` | `push_swim_and_fly_rows` | swim and fly speeds |
| `character_hub.rs:3222` / `:3261` | `push_weapon_damage_total_rows`, `push_thrown_line_damage_total_rows` | weapon damage totals |
| `character_hub.rs:3338` / `:3417` | `push_weapon_attack_enhancement`, `with_full_attack_terms` | attack plus enhancement, size and bow penalties, iteratives |
| `character_hub.rs:3438` | `push_two_weapon_attack_rows` | two-weapon attacks |
| `character_hub.rs:3301` | `push_racial_and_class_skill_rows` | racial and class skill rows |
| `character_hub.rs:3818` | `budget_from_the_saved_intelligence` | skill budget |
| `apps/desktop/src-tauri/src/print/blocks/skills.rs:72` | `skills_breakdown` (+ `key_ability` :122, `armor_check_applies` :131) | printed ranks (sums `skill_allocations`), ability modifier (from `snapshot`), armour-check mark (from rule tags) |
| `print/blocks/skills.rs:22` | `skills` | sums ranks for the "no total" lines |
| `src/rules_core/pilot_compute/class_casting_tables.rs` | `explain_tabled_caster_spell_rows` and the per-class tables | engine code, but hand-transcribed LST data, not interpreter output |
| `src/rules_core/pilot_compute_corpus.rs:1093` | `armor_check_penalty_from_corpus` | adds Fighter armour training by hand (`fighter_armor_training`) |

The TS models I sampled do not compute rule numbers: `encumbranceTabModel.ts` says so in its header, and `weaponsTabModel.ts`, `attackPanelModel.ts` and `spellsPerDayModel.ts` showed no arithmetic in my awk scan. The exception is `skillsModel.ts:193`, which computes max ranks as `floor((level+3)/2)`.

## 4. The five generic changes that would close the most rows

Mechanism counts come from `awk -F'\t' 'NR>1{n[$5]++} END{for(k in n)print n[k]"\t"k}' $D | sort -rn`. Each row total sums those counts and is derived with `awk -F'\t' -v re='^(m1|m2|…)$' 'NR>1 && $5 ~ re{n++} END{print n}' $D`.

**Every figure is an upper bound.** These mechanisms read `absent` on the Codex side; all 4268 skill-part rows are `absent`, for example (`awk -F'\t' '$5=="skill-parts-no-engine-row" && $4=="absent"' $D | awk 'END{print NR}'`). A new row closes a difference only when its value equals PCGen's. Where it does not, the row becomes a value difference under another mechanism. How many land equal is unmeasured (**estimate**: unknown until the comparison runs).

### C1. Part rows: emit the terms of every total the hub or engine already sums (~5067 rows)
- **Build:** one helper, used where a total is assembled, that pushes each term as its own row:
  - `skill.ranks.<s>`, `skill.ability.<s>`, `skill.armor_check.<s>`, `skill.misc.<s>` (misc = total − the other three) from the `SkillTotalTerms` that `push_skill_total_rows` already holds;
  - `save.<s>.misc`, `attack.{melee,ranged}.misc`, `initiative.misc` / `.bonus`, `ac.base` (the constant 10), `ac.dodge`;
  - `level` (`character_level`) and `sr` (`snapshot.spell_resistance_bonus`);
  - the character's `armor_check`, `max_dex` and `spell_failure` (from `compute_equipment_effects`).

  Then add those ids to `codex_view` (`ENGINE_ROWS` plus prefix arms). The interpreter does not change.
- **Closes:** skill-parts-no-engine-row 4268 + total-parts-no-engine-row 522 + level-and-spell-resistance-no-engine-row 116 = 4906. It also closes the character-level part of armour-and-shield-lines-no-engine-row: 161 (`awk -F'\t' '$5=="armour-and-shield-lines-no-engine-row" && $2 !~ /^(armor|shield)\./' $D | awk 'END{print NR}'`). Total: **5067**.
- **Files:** `apps/desktop/src-tauri/src/character_hub.rs` (`push_skill_total_rows`, the save, attack and initiative assembly), `src/rules_core/pilot_compute_corpus.rs` (ACP, max Dex and spell failure as rows), `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` (`codex_view`), and `print/blocks/skills.rs` (read the rows; drop the re-derivation).
- **Risk:** low code risk, but the values are untested against PCGen. `misc` is defined differently on each side. PCGen's `acheck` is a flag (`NONE` is one sample value), not a number. The armour-check-penalty mechanism (112 rows) shows the ACP value already differs, so those rows will move to a value difference rather than close. The skill total stays a hub twin unless it moves into `rules_core`. The right home is the engine, and that is the larger change.

### C2. Encumbrance rows: render the engine's `EncumbranceComputation` (1305 rows)
- **Build:**
  - Push `carried.weight`, `carried.load`, `load.light`, `load.medium` and `load.heavy` rows from `corpus_derived.encumbrance`. The engine already computes them in `compute_encumbrance`, called at `pilot_compute_corpus.rs:304`.
  - In the sidecar gate, emit `gear.<line>@<place>.weight` from `compute_encumbrance(...).per_item`. The sidecar already links `codex::rules_core`, as its Pack B `sf_loadout` path shows.
  - Data side: convert `WT` (today `Metadata`) to a number on the equipment rule, and apply EQMOD weight changes. That gives weight one LST-derived source in place of the transcribed `weight_lbs`.
- **Closes:** load-and-carried-weight-no-engine-row 290 + gear-weight-not-read 1015 = **1305**.
- **Files:** `character_hub.rs` (rows, or a `codex_view` read of `corpus_derived.encumbrance`), `crates/codex-ingest/tests/pcg_import_parity.rs` (`codex_view`), `src/rules_core/encumbrance.rs` (unchanged if only exported). Optionally `sheet_rule/convert.rs:2065` plus `table.rs:118` (WT).
- **Risk:** `unresolved_item_ids` (items with no record) weigh 0. Item-kept-not-carried (120) and mis-named items will make weights differ. Bundle weight against PCGen's `QTY` needs the sidecar's existing bundle division (`record_base_quantity`). The 1015 count is per gear line, so one wrong item weight also moves `carried.weight`.

### C3. Item-line rows keyed by the copy, with the record's own parts (~1453 rows, +112 if modifiers attach)
- **Build:**
  - Engine weapon, armour and shield rows name the **copy**: its custom name in `equipment_sets.copies[...].name`, which the sidecar already uses. They do not name the base record ("with the equipped {key}", `pilot_compute_corpus.rs:884`).
  - Per line, emit `basedamage`, `mult`, `category`, `totalac`, `accheck`, `maxdex` and `spellfail`.
  - Emit a shield-bash weapon line for a held shield.
  - In the interpreter, convert equipment `ACCHECK`/`MAXDEX`/`SPELLFAILURE` to `Number` lines with a target (today `StatBlock` prose) and stop dropping `BONUS:EQM*`, so `equipment_modifier` rows (already structured `Other("armor accheck")`) apply to the copy by `ItemHas`. That replaces `apply_attached_armor_qualities` with data.
- **Closes:** weapon-row-names-the-base-weapon 709 + weapon-line-parts-no-engine-row 147 + shield-as-a-weapon-line 147 + second-copy-of-a-weapon 39 + weapon-with-no-codex-row 30 + armour-or-shield-bonus-of-an-item 6 + item-level armour/shield lines 375 (`$2 ~ /^(armor|shield)\./`) = **1453**. armour-check-penalty (112) closes too, but only if the import attaches the copy's modifiers.
- **Files:** `src/rules_core/pilot_compute_corpus.rs` (weapon rows), `src/rules_core/equipment_effects.rs`, `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` (2613, 2730, 2065) and `table.rs`, `character_hub.rs` (`push_weapon_*`), `pcg_import_parity_desktop.rs` (`codex_view` weapon keying). It also regenerates `data/sheet_rules` (`sheet_rule_convert --write`).
- **Risk:** the highest of the five. It changes row ids that panels and print read (`combat.weapon_attack_bonus.<slug>`), so the UI, print and the 3 hub weapon functions must follow. It regenerates the whole sheet_rules package, and the converter's `--check` and the census baselines move. Name matching depends on the import naming copies, which is mechanism item-kept-not-carried and is not closed here.

### C4. Casting rows from LST, one engine function for every caster (649 rows)
- **Build:**
  - Convert PF1 class `CAST:`, `KNOWN:`, `SPELLSTAT:`, `BONUSSPELLSTAT:` and `MEMORIZE:` into class-level records. The Pack B path `sf_spell_progression` already does this, so extend it to PF1.
  - One `rules_core` function emits `class_spell.<class>.{total_spells_per_day,spells_known,spell_save_dc}.spell_level_<n>`, concentration and caster level for every held caster class. It also emits per-spell CL, DC and uses rows for chosen spells, racial `SPELLS:` (already converted, `convert.rs:2779`) and item spells (`item_spell_rows` exists).
  - This replaces the per-class tables in `class_casting_tables.rs` and the per-class casting code.
- **Closes:** casting-no-engine-row 220 + per-spell-numbers-no-engine-row 106 + racial-spell-like-abilities 73 + item-spell-numbers 121 + psionic-manifesting-numbers 111 + casting-row-read-value-differs 18 = **649**. The psionic rows close only in part, because power points are not slots.
- **Files:** `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` (`sf_spell_progression` → system-neutral; 2065 Metadata list), `src/rules_core/pilot_compute/class_casting_tables.rs`, the `class_*` casting modules, and `pcg_import_parity_desktop.rs::casting_field`.
- **Risk:** medium-high. It retires hand tables that today's gates pin, and some 29 class-list rows already have rulings. Bonus spells from the key ability, domain slots (the domain-slot-counted-apart ruling) and per-day spells from a key-ability score of 0 must match PCGen.

### C5. Held-record ability rows from the rendered sheet rules (574 rows)
- **Build:**
  - Emit an `ability.<fold(name)>` row, or read `sheet_lines` in `codex_view`, for every held sheet rule of kind `class_feature`, `race_trait` or `ability` that the interpreter marked visible (`VISIBLE`, `OUTPUTNAME` are already read, `convert.rs:2157/2178`).
  - Emit class- and race-granted feats from the held set's `ABILITY:…|AUTOMATIC` grants (converted at `convert.rs:2855`) into `selected_feats` on import.
- **Closes:** special-ability-no-engine-row 431 + class-granted-bonus-feats 102 + class-granted-proficiency-feats 41 = **574**.
- **Files:** `apps/desktop/src-tauri/src/character_hub.rs` (`sheet_lines` → rows, near `:1079` `held_set`), `pcg_import_parity_desktop.rs::codex_view`, and the import's feat mapping in `crates/codex-ingest/src/pcg_import/`.
- **Risk:** name forms differ from PCGen's `SA` names (the mechanism text says a name-form mismatch reads the same). The held set may hold features of options a build left unchosen. Granted feats also move the feat-target mechanisms (73 + 3).

**All five together:** 5067 + 1305 + 1453 + 649 + 574 = **9048** of 10298 rows, as an upper bound. That rises to 9160 if armour-check-penalty closes.

**Left out of the five:**
- monster-character-refused 381 and drone-file-refused 61: import refusals; a refusal fix, not an export.
- baseline-attack-figure 90: a ruling.
- item-kept-not-carried 120: import name matching.
- tiefling-aasimar-ability-modifiers 71: race data.
- The long tail of mechanisms with 1–30 rows each.

## What I did not check
- I built and ran nothing. No row count above is confirmed by a comparison run.
- I did not check whether the rules_tables `weight_lbs` match PCGen `WT` for the items in the 1015 gear rows.
- I did not check whether the import attaches EQMOD (`applied_modifiers`) to mithral, darkwood or masterwork copies.
- I did not open the PCGen oracle. The pin was read only from `_report.json` (`oracle_pin`), and `fetch-pcgen-oracle.sh --check` was not run.
- I did not read most of `sheet_rule.rs` (4623 lines). I read its public functions and `CharacterFacts.skill_totals`, but not `render_sheet` in depth.
- I did not read the TS panels beyond the awk scan.
- I did not reconcile 10298 (table rows) with the scout's 10993.
