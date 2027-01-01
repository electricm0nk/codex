---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: content-unit-inventory
date: 2026-12-05
status: planning — baselines measured 2026-12-05 unless marked
---

# STC-46 Content-Unit Inventory

What this package counts, with the baseline and the command. Pack A figures are counts only; run them in
`$CODEX_PACK_A_DIR` at its `main` `4004b2d` (v0.1.0).

| Unit | Baseline | Command | Target |
|---|---|---|---|
| Pack A kinds / records | 42 / 1,620 | `python3 -c "import json;m=json.load(open('src/MANIFEST.json'));print(len(m['kinds']),sum(m['kinds'].values()))"` | 41 / 1,622 at v0.2.0 (measured by E4.MC, 2026-12-07): +1 `derived_value` and +1 `slot_container`, the two records D-4 as widened names; kinds `armor` and `civilian_armor` moved into `item` (31 records); no other new record (R-17) |
| Pack A's own checks | `OK: 42 kinds, 1620 records`; `Ran 45 tests … OK` | `python3 scripts/pack_check.py`; `python3 -m unittest discover -s tests` | pass at v0.2.0, now through `codex-pack-check` |
| Pack A unresolved pointers | 66 (plus 6 unresolved masteries) | the `test_pack_refs` output lines of the unittest run | each carries `unresolved: true` and a note, which the checker accepts |
| Pack A `creation_step` records | 7 | `python3 -c "import json;print(len(json.load(open('src/creation_step.json'))))"` | 7 of 7 mapped to screen pieces (E1.3) |
| Pack A `derived_value` records with a formula | 13 of 14 | `python3 -c "import json;d=json.load(open('src/derived_value.json'));print(sum(1 for x in d if x.get('formula') is not None),len(d))"` | 13 of 13 parse (E1.2) and compute (E3.5) |
| Pack A `sheet_field` records | 119 | `python3 -c "import json;print(len(json.load(open('src/sheet_field.json'))))"` | 119 placed or listed by reason (E4.2) |
| Pack A (kind, field) pairs | not measured | E0.2's `scripts/pack_shape_census.py` | every pair the engine reads has a schema (E1.1) |
| Checker rules ↔ docs rules | 0 / 0 | E1.MC and E2.MC tables | every rule has a check and every check a doc line (R-18) |
| New-folder words matching the guard | n/a (folders do not exist) | `bash scripts/verify.sh --only name-terms` | 0 |
| Systems on today's path that load and print | 3 (Pathfinder 1e, Starfinder 1e, Pack B's game) | E0.3's print golden tests | 3, unchanged (R-13) |
| Systems on the pack path | 0 | the pack screen's list | 2: the example pack and Pack A |

**Does not cover:** Pack B (its pack is not loaded here); time (no timing is taken at authoring); PCGen game modes.
