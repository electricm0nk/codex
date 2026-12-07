# E4.7 scout (read-only)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47; lead tree HEAD equal, clean). Dependency E0.MC = complete; E4.7 row = todo.
Plan read: stc-45 .../epic_4/scout/E4.7.md (a lead, not evidence).

## Still holds (each re-derived at the SHA)
- RED reproduces: lead's command -> exit 1, last line "list (b): 55 lines not matched of 234 EQUIPNAME lines ... in our data, not matched=1 ..." ; census itself exits 0 with `list (a): 1780 rows of 8119` (copy-base-name=1355 outputname-placeholder=111 key-as-name=314; pi-neutral=75, no-PCGen-record=2). Out: $HAND/logs/census.out, $HAND/census/equipment-names.tsv.
- awk 'NR>2{n++}' on census TSV = 1780; (Base) copy-base rows = 198; PCGen names led by `|` among key-as-name = 32.
- Corpus (Base) records, core_rulebook/equipment: 198 = 172 no raw_tokens + 23 with BASEITEM + 3 tokens but no BASEITEM (python, one implementation). So 175 need BASEITEM carried first.
- Template predicate over all 8,419 rules_tables rows with key/name/cost_gp: old (name==key+" (Base)") 55, new (a "<key> (Base)" row exists) 55.
- Code anchors: ir_converter.rs base_item_of (BASEITEM token, else name ending " (Base)" when name != KEY); equipment_catalog.rs hidden_from_market (:744-751) and (Base) skip loop (:560-565), market_name (:755); market_counts.rs:62; settle_equipment_prices.rs:342; market_price_census.rs:85; equipment_resolver.rs fn equipment_catalog_rows :224, mod tests :595, widening_leaves_every_crb... :663, resolve_catalog_row :570; equipment_record_name used print/blocks/gear.rs:113, print_pf_blocks.rs:3509, pilot_compute_corpus.rs:256,266; display_name.rs APPROVED = 201 rows.
- Settled bundle still holds "Potion" (core_rulebook/_settled/equipment.json:58068, 74455).

## Moved (3)
1. Map path: card says artifacts/epic_4/names-map.tsv; plan says artifacts/epic_4/e4.7/names-map.tsv. Card wins: epic_4/names-map.tsv. (cmd: grep names-map in epic-breakdown vs plan)
2. The committed list (a) TSV exists only under the stc-45 package dir (git ls-tree | grep equipment-names). Do not read it by path in code or tests; build the map from a fresh census run (--out-dir), which reproduced 1780 rows.
3. List (b) figures: plan quoted matched=857 (sample read); without CODEX_SAMPLE_DIR the census says matched=153, 55 lines not matched. Not a change in the data; a different instrument input. Receipt must name which.
(Also: no apply script exists yet: ls scripts | grep apply -> only apply_raw_token_map.py, a model; census script is scripts/equipment_name_census.py with scripts/tests/test_equipment_name_census.py.)

## File list (closed-under-change; run files_you_own.py to confirm)
data/rules_tables 7 tables of list (a) (+ re-stamp by rules_tables_package --write); data/corpus/*/equipment/** mapped records (BASEITEM first, buckler first), data/corpus/*/_settled/equipment.json via gen_settled_corpus; src/rules_core/rules_catalog/golden_digests.txt (ids the golden test names only); src/rules_core/equipment_resolver.rs (test); apps/desktop/src-tauri/src/equipment_catalog.rs + tests/market_counts.rs (Q3 granted); crates/codex-ingest/src/bin/settle_equipment_prices.rs:342 and apps/desktop/src-tauri/tests/market_price_census.rs:85 (same name test; outside card list -> need grant or declined); scripts/equipment_name_census.py (+test) for `|`-led names; new apply script + test + docs/testing/test-inventory.tsv row; artifacts/epic_4/names-map.tsv and e4.7 receipt. display_name.rs: keep every APPROVED row.

## RED command
The lead's command above (exit 1, line "list (b): 55 lines not matched of 234 ..."); resolver test RED: a_potion_and_the_darkwood_buckler_carry_their_own_names style test in equipment_resolver.rs fails with names "Potion" / "Light Wooden Shield (Base)".

## Open questions and defaults (D-14)
- Q1 equipmod names: lead default (a) PCGen name, leading `|` dropped, census learns `|`-led matches without it. 30 PCGen names shared by 71 rows stay duplicates. Equipmod keys repeat: address by table+key+old name.
- Q2: lead default (a) rules tables + corpus + settled bundle, BASEITEM carried first, buckler proven first.
- Q3: yes (granted). Extra: settle_equipment_prices.rs:342 and market_price_census.rs:85 are not named in the grant; ask for them in the fix/build (declined naming the file if refused).
- Unproven: adding raw_tokens to 172 tokenless records may change no_raw_tokens price cause (settle_equipment_prices.rs:200-207, fixtures/market/corpus-price-causes.json) and converter output; prove on buckler.
- Not covered: saved characters holding old names; 4 ids (sling_bullet, studded_leather, scroll_case, mug) stop resolving by name (plan's emulation, estimate); no cargo was run by this scout.
