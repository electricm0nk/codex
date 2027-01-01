# Cycle receipt: E3.1 Pack tab

- **Card ID:** CODEX-61 (E3.1)
- **Status:** complete
- **Base:** `origin/tranche-49` at `4f1542263b`; branch `stc49/E3.1`, worktree `.worktrees/stc49-E3.1`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `baed221fc5` on the branch before the rebase; the landed SHA is the one the push to `tranche-49`
  reports (named in the card's Done comment).
- **Build scope:** AGENTS.md rule 10: the unit tests of the gear files (`npm test -- characterHub/gear
  characterHub/loadout characterHub/Loadout characterHub/GearDetail`, 10 files) plus `npm run typecheck`, through
  `scripts/run_tests.sh` (guest `test-01`), at `4f1542263b` plus this card's tree. Not the whole `npm test` and not
  the full check: the pull request check runs them.
- **YouTrack:** `Done` at the end step (read back in the agent's answer); comments by this card: 3 (start, RED, Done).
- **Found cards:** none made. The name guard's 2 hits against `origin/develop` are in
  `artifacts/epic_4/CODEX-65_cycle_receipt.md` (lane N), already CODEX-103.
- **Smoke rows this change breaks or needs (for E6.2):**
  - **Breaks** (their marker or `expect` reads a container-content row as `<name><weight> lb · In <container>` or
    `… · Carried`; on the Pack tab a row now reads `<weight><type><name> · <location>`, and Pack has no "Carried"
    section). Command: the Python walk over `spec.json` for `marker`/`expect` matching `lb · (In |Carried)`,
    17 rows: `import-pcg-sample-report sheet-equipment-equip sheet-equipment-unequip
    sheet-gear-arrows-split-quiver-backpack sheet-gear-capacity-override sheet-gear-container-nest
    sheet-gear-container-over-capacity sheet-gear-container-table-discard sheet-gear-container-tables
    sheet-gear-customize sheet-gear-discard-filled-container-asks-empty-first sheet-gear-move-to-carried
    sheet-gear-move-to-slot-kinds sheet-gear-sacks-one-row sheet-gear-set-create-activate
    sheet-market-buy-quantity-stack sheet-market-create-item-carried`. Some of them were already moved by E1.1's
    tabs (the screen opens on Loadout); E6.2 re-pins them.
  - **Needs:** (1) Pack tab sort: open Pack, click `pack-sort-name` twice; the arrow reads ▼ and a bag's contents
    are in reverse name order, the bags in their order; (2) the note: `pack-note` reads `Worn in slots: <n> lb` and
    one line per worn slotless item (a worn backpack: `Backpack: 2 lb, holds <n> lb`).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearPack.ts` (new) | `PACK_COLUMNS`; `nextPackSort` (same column reverses, a new column starts ascending); `packTable(items, sort, kindOf)`: the tab's top-level items split into loose rows and containers, containers in the given order, each container's contents and each nested container's own sorted at their own level by weight (the engine's, unweighed rows last), type or name; a tie keeps the given order. `packNote(model)`: the sum of `weightLbs` of rows in a slot, the count of such rows with no engine weight, and one line per `equipped` row: its own weight and, for a container, `holds <contentsLbs> lb` from `containerLoads`. |
| `apps/desktop/src/characterHub/gearScreenModel.ts` | `GearRow.weightLbs`: the sum of the row's matched `perItem` lines (the same match `weightLabel` already used), null where the label is "—". `lb` exported. |
| `apps/desktop/src/characterHub/GearScreen.tsx` | Pack tab: the note, a sort row of three buttons (`pack-sort-weight/type/name`, `aria-pressed`, ▲/▼, an `aria-label` naming the direction), a "Not packed" group for loose carried rows, then each carried container's box with rows showing weight and type cells before the name. No worn row and no location sections on Pack. Stash keeps E1.1's sections (E3.2). New prop `kindOf` (`gearKind` over the loaded catalog; "—" until it loads). `section.items.map(gearItem)` became an arrow so the map index is not taken as `columns`. |
| `apps/desktop/src/characterHub/gearPack.test.ts` (new) | below |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `gearPack.test.ts` |

## Tests: red, then green

RED (the card's named one: the sort function sorts across containers). The first `packTable` was one flat sort of
every row. `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && npm test -- characterHub/gearPack'`
on a guest:

```
Error: sort by name: inside each container, containers keep their order: expected Backpack[Torch], Bag A[Apple, Mallet, Zither], Bag B[Pouch[Bead, Coin], Yarn], Bag C[Banana], got Apple, Backpack, Bag A, Bag B, Bag C, Banana, Bead, Coin, Mallet, Pouch, Torch, Yarn, Zither
0/1 test files passed.
```

GREEN: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- characterHub/gear characterHub/loadout characterHub/Loadout characterHub/GearDetail; echo TEST=$?; npm run typecheck; echo TC=$?'`
on guest `test-01` (result `20261214T035207Z-458730`, exit 0, 24 s) → `10/10 test files passed.` `TEST=0`;
`tsc --noEmit` `TC=0`. The first green run had `TC=2` (the map-index bug above), fixed before this run.

| Acceptance (`epic-breakdown.md` E3.1) | Assertion in `gearPack.test.ts` |
|---|---|
| the operator's example: Bag A, B, C, sort by name, contents in name order inside each | `sort by name: inside each container, containers keep their order` |
| a nested container sorts by itself | the same, `Bag B[Pouch[Bead, Coin], Yarn]`; `name reversed, at every level` (`Pouch[Coin, Bead]`) |
| a second click reverses, with an arrow | `a second click reverses`; `a new column starts ascending`; `the first click sorts ascending`; the screen's ▲/▼ (render) |
| columns weight, type, name | `sort by weight`; `sort by type (Armor, Gear, Weapon); a tie keeps the list order`; `the weight/type/name column header is a sort button` |
| an equipped item is not a row | `no equipped item on Pack`; `the helmet is not a row on Pack` |
| the note's total = the sum of the engine's `perItem` weights for the worn-with-slot rows; fails on any other source | `worn-with-slot total from the engine` (28, with the chain shirt's file weight set to 99 and a worn backpack of 2 lb present); `the note reads the perItem rows and nothing else`; `the note follows the engine weights` (helmet 3 → 5 moves the note 28 → 30) |
| one line per worn slotless item | `one line per worn slotless item` (`Backpack: 2 lb, holds 1 lb`) |
| loose items (lead's pick on CODEX-46) | `loose rows by name`; `loose rows reversed` |
| a worn row with no engine weight | `only the weighed rows add up`; `the unweighed row is counted` |

## Choices made in this card

- **Loose carried rows** show as one group "Not packed" above the containers, sorted the same way (lead's pick on
  CODEX-46 was "Loose", first). "Not packed" is the name `technical-design.md §2.6` gives this group; once E3.4
  moves such rows, the group shows only for a failed move.
- **A tie** keeps the list's order (non-containers A–Z, then containers), so a sort by type is name order inside a
  type.
- **A row the engine gives no weight** sorts last under the weight column in both directions.
- **The note** counts worn-with-slot rows without an engine weight in words instead of adding a guess.
- **No over-capacity tag in the container header**: that is E3.3 (D-9); the existing over-capacity warnings and the
  capacity label stay as they were.
- **The filter** (All / Equipped / Not equipped) still narrows the top-level rows on Pack, as on the other tabs.

## Audits (`workflow-instruction.md §6`)

1. Bundle-tag leaks (against `origin/develop`): no output.
2. No-stub (against `origin/develop`): no output.
3. Name guard: this card's diff against `origin/tranche-49`: `name-terms: stdin 504 lines, 0 hits`. Against
   `origin/develop`: 2 hits, both in `artifacts/epic_4/CODEX-65_cycle_receipt.md` (lane N), already CODEX-103.
4. Wired integration (the four checks, base `origin/tranche-49`):
   ```
   OK_NO_TOKENS
   OK_NO_NOOP_HANDLERS
   OK_NO_MOCK_LEAKS
   OK_NO_WOULD_STRINGS
   ```
5. Write scope (`git diff --name-only origin/tranche-49...`): `GearScreen.tsx`, `gearPack.ts`, `gearPack.test.ts`,
   `gearScreenModel.ts` (lane G), `docs/testing/test-inventory.md`, `.tsv`, this receipt and
   `docs/retro/events/stc49-e3.1.jsonl`.

## Does not cover

- **A real click in a real window.** The sort is proven on `packTable`; the screen is a static render (buttons,
  note, rows). The click, the arrow changing and the re-render are E6.2's smoke rows.
- **The type column with the real catalog.** The test passes a made-up `kindOf`; `gearKind` itself is E1.2's and
  pinned there. Until the catalog loads the column reads "—".
- **`weightLbs` where the engine's lines do not match a row** (several bonuses of one item, a count mismatch): the
  row has no weight, the same rule `weightLabel` already had; such a row sorts last and is counted, not weighed, in
  the note.
- **Stash** keeps E1.1's sections; E3.2 gives it this table.
- **The whole desktop `npm test`** (rule 10): only the gear and loadout test files ran.
