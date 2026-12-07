# E5.1 scout (read-only)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). Base check b7de7a56a5 ancestor: OK. No STC-45 scout plan file read for this card (none named).
Kanban: E5.1 todo; E0.MC and E0.1 complete -> no dependency block.

## Still holds
- RED: `grep -rq 'fn a_monster_race_holds_its_racial_hit_dice_as_class_levels' apps/desktop/src-tauri/src` -> exit 1 (name is only in docs red_checks.tsv, reds.json, epic-breakdown.md).
- convert.rs:2014 MONSTERCLASS arm is gated `GameSystem::Starfinder1e && ctx.record.kind == "race"` (CONVERTER_VERSION "sheet_rule_convert/0.15.0", convert.rs:21). It pushes a grant to `ctx.index.classes.get(CLASS)`; takes class name from `v.split(':').next()` and DROPS the `:<n>` level count.
- class_chassis_sheet_rules.rs:175 `is_conventional()` = no "Monster" tag. Turned away at generic_class_chassis.rs:146 and :373, multiclass_fold.rs:117 (printings_by_slug), class_catalog_generic.rs:159.
- `defense.size_modifier.unknown_race` is class_shared_core.rs:1366 (race_size_for_race_token, race_resolver.rs:1356).
- Oracle (pin 7f818006e3): Couatl `MONSTERCLASS:Couatl Outsider:12`, Dragon (Gold) `MONSTERCLASS:Dragon:8`, Naga (Guardian) `MONSTERCLASS:Aberration:12` + SIZE:L. Matches card (12/12/8).
- data/sheet_rules/bestiary/class has 28 files incl. aberration, couatl_outsider, dragon, guardian_naga.
- E0.1 census: 1869 races with racial hit dice (all pathfinder/), 1809 paizo-only (artifacts/epic_0/E0.1_cycle_receipt.md; `python3 scripts/oracle_harness/monster_class_census.py --check`).

## What moved vs the card text (3 claims)
1. Monster records are NOT in `race/`: they are `data/sheet_rules/<book>/monster/*.json`, kind "monster" (bestiary: 330 monster files, 9 race files; all books: `git ls-tree -r --name-only origin/tranche-47 -- data/sheet_rules | awk -F/ '$4=="monster"{n++}END{print n}'` = 1270; race dirs = 95). Ids are `bestiary:monster:<slug>` (e.g. naga_guardian, couatl, dragon_gold). So the converter arm must match kind "monster" (Pathfinder), not only kind "race"/Starfinder; the card's "also runs for a Pathfinder monster record" is right but the gate is two-part (system AND kind).
2. race_resolver.rs `load_chassis_dir` reads only `<book>/race` through a settled bundle (`settled_corpus::read_race_bundle`, gen_settled_corpus bin); there is no monster path. Loading monster/ is therefore also a settled-bundle producer change (src/bin/gen_settled_corpus.rs, possibly more files) -- not in the card's Files list. A monster record is the existing `monster_catalog.rs` source (reads MONSTERCLASS, line 449) -- a second reader exists; reuse it for size/type/speed rather than a new parser if it fits.
3. The bestiary class records ALREADY gate on the race: couatl_outsider.json `applies = All[Holds Race bestiary:monster:couatl, Holds RaceType Outsider]`; guardian_naga likewise `Holds Race bestiary:monster:naga_guardian`. So the class->race link exists in data; the missing links are (a) the race grant of `<n>` levels (n dropped today), (b) the chassis code accepting a Monster-tagged class (is_conventional), (c) the monster race resolving size.
Also: the monster record's `value Number Const 8` seen on couatl/naga is NOT the HD count (it is attached to SpellcastingLevels); HD n=12 must come from MONSTERCLASS, never from that value. The monster JSON holds no `bestiary:class:` grant today (grep count 0 for couatl, dragon_gold, naga_guardian).

## File list (closed by scripts/files_you_own.py at build)
crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs (+CONVERTER_VERSION bump; tests under crates/codex-ingest/tests/); data/sheet_rules/** (regenerate; token `data`); src/rules_core/race_resolver.rs; src/rules_core/settled_corpus* and src/bin/gen_settled_corpus.rs (ADD; not in card); src/rules_core/pilot_compute/generic_class_chassis.rs, multiclass_fold.rs, class_chassis_sheet_rules.rs (is_conventional), class_shared_core.rs; apps/desktop/src-tauri/src/race_catalog.rs, class_catalog_generic.rs, monster_catalog.rs (read); apps/desktop/src/characterHub/raceRoster.ts (+ raceRoster.test.ts, raceCreationCoverage.test.ts); new test `a_monster_race_holds_its_racial_hit_dice_as_class_levels` in apps/desktop/src-tauri/src; every test pinning a race/class/record count (sweep old+new counts in tests/, src/, apps/); docs/testing/test-inventory.tsv row if a test file is added.

## RED / acceptance
RED (lead): grep above, exit 1. Real-failure RED to quote after writing the test: `cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop a_monster_race_holds_its_racial_hit_dice_as_class_levels` expected to fail with `defense.size_modifier.unknown_race` or `class_chassis.unsupported`. Not run (scout is read-only, no cargo).

## Open questions (D-14 defaults, lead defaults)
1. Which denominator for "monster races that resolve" -- default: report resolved count against E0.1's 1869 (all pathfinder/) and 1809 (paizo), name the gap by mechanism.
2. Two-printing monsters (same slug in several books) -- default: newest printing wins (supersession register ruling).
3. Race picker -- default: one generic pass over all resolved monster races, no per-creature entries; group under a "Monster" section in raceRoster.ts.
4. Settled-bundle producer scope (claim 2) -- default: extend gen_settled_corpus to emit monster bundles in the same pass; if that widens past one cycle, split at converter/engine seam per §5.10.
5. Multi-class monster races (MONSTERCLASS with more than one entry, or a `.MOD`) -- default: name by count in the receipt; grant the first only if the record states one.

## Proof limits
Checked only 3 records (Couatl, Naga Guardian, Dragon Gold); the 1869 population shapes (multiple MONSTERCLASS, kit-granted, .MOD) are not covered.
