# SD-44 intake

Opened 2026-11-29 by the operator. Items are listed in the order the operator raised them.
The full SD-44 package is authored from this list when SD-43 closes.

## 1. Class Features choices SD-43 did not reach (forwarded from SD-43 E3.33 and E3.34)

- **Raised:** 2026-11-29. The operator ruled: "document that work for the next stc package - we will address it next time".
- **Where it came from:** the SD-43 E3.30 census found these cards on 2026-11-28 (commit `82d2b3292b`). They were never dispatched in SD-43. On the SD-43 board they read `forwarded`.
- **Full card text:** `docs/release/SD-43-market-inventory-and-abilities/epic-breakdown.md` sections `### E3.33` and `### E3.34`. The kanban rows are in the same package's `kanban.md`.
- **The census that prints both populations:**
  `cargo test --locked -j 8 --lib ability_budget_class_features_census_every_class_granted_choice_site -- --nocapture`
  It prints the rows that name `E3.33` and `E3.34`. In `src/rules_core/ability_budget.rs`, `UNREACHABLE_CARDS` maps census causes to these card ids (`PI redaction:` and `converter:` map to E3.33, `engine gate:` maps to E3.34). A test checks that each id has a row in SD-43's `kanban.md`. When SD-44 renames the cards, that mapping and the test move with them.

### 1a. SD-43 E3.33: 42 choice sites lost to the converted data (PI redaction 35, converter 7)

The converted data drops something that the grant reads. The main case: a PI-named class's own `DEFINE:` / `BONUS:VAR` of `<Class>LVL` is removed together with the class name (`_tokens.json`: `DEFINE (PI-redacted token)`). So `Golden Legionnaire LVL`, `Twilight Talon LVL`, `Lantern Bearer LVL` and others have no declarer and no contribution, and the pool they gate stays at 0. 7 more sites are converter misses. Acceptance (from SD-43): the census prints no `unreachable` row that this card owns.

### 1b. SD-43 E3.34: 6 pool sites with a gate no character can meet in the engine

The gates by cause:
- own once-only prerequisite: 2 sites (Vigilante Talent ~ Environment Weapon, ~ Harsh Judgment). The record's own `!PREABILITY:1,...,<itself>` is converted as the gate of its own `BONUS:ABILITYPOOL` line, so a character who holds the record never meets it.
- unconverted gate record: 1 site.
- alignment/deity alignment: 1 site.
- companion race: 1 site.
- unmeetable oracle gate: 1 site.

Acceptance (from SD-43): the census prints no `unreachable` row that this card owns.
