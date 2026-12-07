# E0.4 scout (read-only)
SHA read: 3bdb823931fd204b0c7d9a82555ac66969533dd6 (origin/tranche-47; ancestor b7de7a56a5 confirmed). No stc47/e0.4 branch exists; kanban: C0 complete, E0.4 todo, so no carried work.
No STC-47 scout plan for E0.4 exists; the card section is the only brief.

## Claims checked (git show origin/tranche-47:<path>)
- Root reader "Does not cover" lines 30-36, names on 33-35: HOLDS (33 parameterised feat, 34 prepared caster's class list, 35 Starfinder proficiency part).
- Desktop reader line 32 (class list): HOLDS.
- Root line 251 doc comment of feat_name (stem fallback `name.split(" (")`, fn at 253): HOLDS.
- difference-count.txt = 10735: HOLDS.
- Gate awk (FNR<=40) today prints 4 (33,34,35 root; 32 desktop): HOLDS. Lead's RED (exit 1 from the `test ... = 0`) consistent.
Claims moved: 0.

## Where each shape lives
- Parameter: root `feat_name` (l.253) used by pcgen_view feat arms (l.~199, ~235) and the codex_view side (`feat.{id_tail(feat)}` over chosen.selected_feats). Stem fallback drops the parameter. Desktop gate does not compare feats (sidecar's gate does).
- Class list: root SPELLMEM arm l.~233-243 (book "0" chosen only if SPELLLISTKNOWN number >0); desktop SPELLMEM arm l.~257-262 (same rule, l.258 comment). Both skip a prepared caster's book-0 class list.
- Starfinder proficiency: root weapon arm l.~183 keeps only last `-` word of `category=` (comment: proficiency before it not compared).
- Files: crates/codex-ingest/tests/pcg_import_parity.rs; apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs; docs/testing/test-inventory.tsv rows (l.45, l.465) if purposes change. Fold (not the card) writes tests/fixtures/pcg_characters/{differences-sheet.tsv,differences-import.tsv,difference-count.txt}.
- Run to verify: `scripts/run_tests.sh -- cargo test --locked --no-fail-fast -p codex-ingest --test pcg_import_parity` (root) and `python3 scripts/slow_tier.py run desktop` (desktop crate; 6 tests, ~811 s: use nohup + wait_for).

## RED command
The card's awk gate; today prints 4 (exit 1 of the `= 0` test). Then 3 new failing tests, one per shape, named by what they guard (parameter differs = difference; class-list spell differs = difference; proficiency part differs = difference).

## Open questions (D-14 defaults)
1. Does Codex hold the feat parameter on the chosen side (selected_feats id only?). Default: if absent, the new rows are differences with no owner until E0.3 (card says so); do not add engine data.
2. Class-list compare: Codex side has no class-list view. Default: compare PCGen book-0 class-list spells against the engine's class spell list rows if present; else each is a difference (owner via E0.3).
3. Starfinder proficiency: compare full `category=` text vs Codex category with proficiency; default a differing proficiency part is a difference, no engine change.
4. Fold must regenerate lists (PCG_PARITY_OUT) and count may rise (D-10 permits); card must not hand-edit the lists.
Not covered by this scout: the sidecar/desktop code paths below line 275 and the Starfinder codex_view category side were not read in full.
