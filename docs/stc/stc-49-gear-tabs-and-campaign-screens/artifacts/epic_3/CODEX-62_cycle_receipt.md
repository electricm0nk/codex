# Cycle receipt: E3.2 Stash tab (CODEX-62)

- **Card ID:** CODEX-62
- **Status:** complete
- **Base:** origin/tranche-49 at b0d475094a
- **Change:** `apps/desktop/src/characterHub/GearScreen.tsx`: the Stash tab renders the Pack table (`packTable`, weight/type/name sort buttons, weight and type cells) over every row whose place is stash; own sort state; loose not-carried rows in a "Loose" group; the Not Carried header, its add form and its drop zone are kept.
- **Test:** `apps/desktop/src/characterHub/gearStash.test.ts` (row added to `docs/testing/test-inventory.tsv`). A not-carried chest holding Ingot and Candle plus a loose Anvil: all four rows on Stash and none on Pack; Stash has `stash-sort-weight|type|name`.
- **RED:** `Error: Stash shows the weight column header as a sort button` (Stash still rendered plain rows). **GREEN:** same file passes after the change.
- **Gate (via `scripts/run_tests.sh`, guest test-01, SHA b0d475094a + uncommitted tree):** gearStash, gearPack, gearScreenModel (25 cases), gearPlaces (6), loadoutList (5), loadoutSlots (5), GearDetail test files pass; `npm run typecheck` clean. Not the full suite (AGENTS.md rule 10).
- **Audits vs origin/develop:** tag leaks none; no-stub tokens none; name guard exit 0 (0 hits); four-check doctrine audit: OK_NO_TOKENS, OK_NO_NOOP_HANDLERS, OK_NO_MOCK_LEAKS, OK_NO_WOULD_STRINGS; test-inventory check ok (1431 = 1431).
- **YouTrack:** Done (comment count 3 at end)
- **Found cards:** none
- **Smoke rows this change breaks or needs:** none identified; the testids `pack-sort-*`/`pack-table` are unchanged on Pack, Stash gains `stash-sort-*`/`stash-table`. E6.2 should confirm by `grep -n 'gear-location-notCarried\|stash' apps/desktop/scripts/ui-smoke/spec.json`.
- **Does not cover:** a real imported character; sorting behaviour on Stash (shared `packTable`, proven on Pack only); pack/vault icon moves (E3.3); deep nesting of a not-carried container beyond one level.
