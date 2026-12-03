# STC-45 intake (SD-45)

Opened 2026-11-30 by the operator: *"SD-44 should be test work only. The other cards that we had kicked to SD-44 should be moved to SD-45."*
Items are listed in the order the operator raised them. The full SD-45 package is authored from this list when SD-44 closes.
SD-45 is also the operator's feedback round on SD-43 (SD-43 ruling 22b-1), which SD-43's docs named SD-44 until 2026-11-30.

## 1. Class Features choices SD-43 did not reach (forwarded from SD-43 E3.33 and E3.34)

- **Raised:** 2026-11-29 (SD-44 intake item 1); moved here 2026-11-30. The operator ruled: "document that work for the next stc package - we will address it next time".
- **Where it came from:** the SD-43 E3.30 census found these cards on 2026-11-28 (commit `82d2b3292b`). They were never dispatched in SD-43. On the SD-43 board they read `forwarded`.
- **Full card text:** `docs/stc/stc-43-market-inventory-and-abilities/epic-breakdown.md` sections `### E3.33` and `### E3.34`. The kanban rows are in the same package's `kanban.md`.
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

## 2. SD-43's forward-scope register and feedback round

- **Raised:** 2026-11-22 (SD-43 ruling 22b-1, "SD-44 is a feedback round, not unfinished scope"); moved from SD-44 to SD-45 on 2026-11-30.
- **What:** the operator's hands-on feedback on every SD-43 screen, and the planned deferrals DEF-1 to DEF-7 in `docs/stc/stc-43-market-inventory-and-abilities/forward-scope-register.md`, each with its condition, checker and revisit command. SD-45's scoping session runs those revisit commands.

## 3. Process changes from the STC-44 retrospective

- **Raised:** 2026-12-03 (`docs/retro/test-and-package-hygiene-retrospective.md` §6 and §8).
- **What:** (1) a wait helper for background jobs: it refuses to start unless the watched pid, run id or file
  exists, always has a time limit, and at the limit prints the state and returns; (2) tool trials are timed on a
  sample, with one full baseline at the start and one full run at the end; (3) `scripts/files_you_own.py` runs in
  the dispatch prefix before the agent's first command; (4) `scripts/test_timing.py` marks a run `busy` when
  another cargo starts during it; (5) the run script reads `kanban.md` at each step, so a discovered card is
  seen; (6) a receipt's suite figure names its command and scope; (7) the six stale advisory values in
  `scripts/verify-baselines.env` are updated.
