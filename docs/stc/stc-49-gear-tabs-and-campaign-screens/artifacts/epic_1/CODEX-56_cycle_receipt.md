# Cycle receipt: E1.2 Item kind and slotless wearable

- **Card ID:** CODEX-56 (E1.2)
- **Status:** complete
- **Base:** `origin/tranche-49` at `90922ea7e8`; branch `stc49/E1.2`, worktree `.worktrees/stc49-E1.2`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `b07ed38eac` before the rebase; the landed SHA is the one the push to `tranche-49` reports (named in
  the card's Done comment).
- **Build scope:** the card's gate only (`epic-breakdown.md §3`, AGENTS.md rule 10): the four gear test files plus
  `npm run typecheck`, through `scripts/run_tests.sh` on guest test-01, at `90922ea7e8` plus the uncommitted tree
  (the content of `b07ed38eac`). Not the full `npm test` and not the full check: the pull request check runs those.
- **YouTrack:** `Done` at the end step (read back in the lead's answer); comments by this card: 5 (start, RED, ruling,
  GREEN+push, Done). Tag `needs-todd` set: one ruling decided without the operator (below).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none known. No `spec.json` gear row uses a clothing or tattoo item
  (`python3` scan of `spec.json` rows with `gear` in the id for `Outfit|Clothing|Tattoo|Explorer`: no output). E6.2 may
  add a row: a carried outfit shows on the Loadout tab.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearKind.ts` (new) | `gearKind(itemId, catalog)`: `weapon`, `armor`, `gear`, `magicItem`, `custom`, `unknown`; `gearKindLabel`; `gearCatalog` (key and legacy `item:` name → catalog row); `catalogEntryOf`; `isSlotlessWearable(row, catalog)` |
| `apps/desktop/src/characterHub/GearScreen.tsx` | `GearScreen` loads the catalog once per app run (`loadGearCatalog`, a module promise; a failed load is dropped so the next screen retries) and passes `slotlessWearable` to `GearPanels`, which passes it to `gearPlaces`. A failed load shows its message as an alert above the tabs; the tabs still work, with no slotless row counted as worn |
| `apps/desktop/src/characterHub/gearKind.test.ts` (new) | the kind and wearable test |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `gearKind.test.ts` |
| `docs/stc/.../progress.md` | one `## DISCOVERED` line for the ruling |

## The categories a held item can have, and their kinds

Command (every `EquipmentCategory` variant the catalog serves verbatim as `category`, by how many books declare it):

```
for f in $(grep -rl 'pub enum EquipmentCategory' src); do awk '/pub enum EquipmentCategory/{f=1;next} f&&/}/{exit} f{gsub(/[ ,]/,"");print}' $f; done | sort | uniq -c
     10 ArmsArmor
      7 Equipmods
      9 General
      9 MagicItems
```

Plus two values the backend writes outside that enum: `Equipmods` for every PU row (`loadEquipmentCatalog.ts` doc) and
`Custom` for a created item in `describe_held_equipment` (`character_hub.rs`, the `CUSTOM_ITEM_PREFIX` branch).

`category` alone cannot give the operator's kinds: `ArmsArmor` holds both weapons and armor. So the kind is the
Market's rule (`market_category_of`, `equipment_catalog.rs`), on `category` plus the record's `TYPE:` tags, first hit
wins:

| Catalog data | Kind | Label |
|---|---|---|
| `category` `MagicItems`, or a magic marker tag (`MAGIC_MARKER_TAGS`, `body_slots.rs`), or `Rod/Staff/Wand/Scroll/Potion/Wondrous` | `magicItem` | Magic item |
| tag `Barding` | `gear` | Gear |
| tag `Ammunition/Ammo/Stack` | `weapon` | Weapon |
| tag `Shield` or `Armor` | `armor` | Armor |
| tag `Weapon` | `weapon` | Weapon |
| anything else in the catalog (`General` goods; `Equipmods`, which no character holds as an item) | `gear` | Gear |
| a `custom:` id (a created item; the catalog never holds one) | `custom` | Custom |
| any other id the catalog does not hold | `unknown` | Unknown |

The three tag lists are pinned to the Rust source by the test (it parses `MAGIC_MARKER_TAGS`, `MAGIC_KIND_TAGS`,
`AMMUNITION_TAGS` out of the `.rs` files and compares), so a change on the engine side turns this test red.

## The slotless-wearable rule

Rule: a row with `slot === 'none'` is worn when the engine weighs it as a container (`row.isContainer`), or its catalog
row is tagged `Container`, or tagged with a place `data/equipment_types.json` lists with `body_slot: "none"`
(`Clothing` = Torso, and the ten `Tattoo …` places). That tag list is pinned to the data file by the test.

Command and output (denominator: every record of `data/equipment_types.json`):

```
python3 - <<'EOF'
import json
d=json.load(open('data/equipment_types.json'));t=d['types']
none_tags={g for s in d['slots'] if s['body_slot']=='none' for g in s['tags']}
slot_tags={g for s in d['slots'] if s['body_slot']!='none' for g in s['tags']}
sel=[n for n,v in t.items() if 'Container' in v or set(v)&none_tags]
slotless=[n for n,v in t.items() if not set(v)&slot_tags]
sel_slotless=[n for n in sel if n in set(slotless)]
print('records',len(t)); print('selected (Container or slotless-place tag)',len(sel))
print('  of which Container',sum('Container' in t[n] for n in sel),' slotless-place tag',sum(bool(set(t[n])&none_tags) for n in sel))
print('records with no body-slot tag',len(slotless),' selected among them',len(sel_slotless))
for k in ['Backpack','Pouch (Belt)','Bandolier','Rope (Hemp/50 ft)','Potion of Cure Light Wounds','Chest','Barrel','Horse (Light)','Wagon']: print(' ',k, k in sel)
EOF
records 10674
selected (Container or slotless-place tag) 424
  of which Container 282  slotless-place tag 144
records with no body-slot tag 6344  selected among them 273
  Backpack True
  Pouch (Belt) True
  Bandolier True
  Rope (Hemp/50 ft) False
  Potion of Cure Light Wounds False
  Chest True
  Barrel True
  Horse (Light) True
  Wagon True
```

"No body-slot tag" approximates the engine's `slot === 'none'` by the data's slot tags; the engine's own slot comes
from `body_slots.rs` and is what the code reads. The data file covers all PF data (10674 records); the catalog the
frontend loads is a 3830-record subset of it (next section).

**Ruling, decided without the operator (`needs-todd` on CODEX-56).** The data cannot tell a worn container from one that
is not: `Backpack` is `Goods.Container.General.Resizable`, `Chest` is `Goods.Container.General`, and the corpus records
(`data/corpus/core_rulebook/equipment/general/{backpack,chest,barrel,sack,pouch_belt}.json`) carry the same tokens
(`TYPE`, `CONTAINS UNLIM|Any`, `COST`, `WT`). `Resizable` is no rule: it drops Bag of Holding, Handy Haversack, Spell
Component Pouch and Backpack (Carrier) (`Container` and not `Resizable`: 145 records with no body-slot tag). Options
written on the card: (1) every container plus the slotless-place tags; (2) the same minus a hand-made tag list;
(3) a backend field from a data source that does not exist. **Pick: 1.** It over-includes chests, barrels, vehicles
and mounts and excludes no real wearable; since a carried container is a Pack header whatever this rule says (E1.1),
the over-inclusion only lists such an item on the Loadout list (E2.2). Marked in code with a `shortcut:` comment.

## What the catalog join costs

- **Records:** one `list_equipment_catalog` call returns 3830 records (`loadEquipmentCatalog.ts` doc; pinned by the Rust
  test `catalog_spans_every_ingested_book_with_their_real_counts` in `equipment_catalog.rs`; not re-run by this card,
  which starts no cargo). `gearCatalog` builds one map of at most 2 × 3830 keys (key and legacy name; estimate, the
  real count is lower by the shared legacy names).
- **When:** at the first mount of the gear screen in an app run.
- **Loaded once:** yes. `loadGearCatalog` keeps the promise at module level, so every later gear screen, for any
  character, reuses it. A failed load is not kept. The Equipment Catalog screen keeps its own separate load (not
  changed).
- The held list is not re-read for it: the join is by `itemId` in the frontend; no backend change.

## Test names, red then green

- **RED** at `90922ea7e8` + tree, guest test-01, with `gearKind.ts` exporting functions that returned nothing:
  `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- characterHub/gearKind'` →
  `Error: kind of Longsword (Base): expected weapon, got undefined` / `FAIL src/characterHub/gearKind.test.ts` /
  `0/1 test files passed.`, exit 1. The reason the card names: the kind function returns nothing for a held row.
- **GREEN** at `90922ea7e8` + tree (= `b07ed38eac`), guest test-01:
  `npm test -- characterHub/gearKind characterHub/gearPlaces characterHub/gearScreenModel characterHub/GearDetail` →
  `GearDetail.test.ts: all assertions passed`, `gearKind.test.ts: 6 cases passed`, `gearPlaces.test.ts: 6 cases passed`,
  `gearScreenModel.test.ts: 25 cases passed`, `4/4 test files passed.`, `TEST_EXIT=0`; `npm run typecheck` `TC_EXIT=0`.

## Acceptance

| Item | Holds | Evidence |
|---|---|---|
| A test gives the kind for one item of each broad kind and for a custom item | yes | `gearKind.test.ts` case 1: Longsword (weapon), Arrows (20) (weapon), Chain Shirt (armor), Heavy Steel Shield (armor), Backpack and Rope (gear), Potion and Cloak of Resistance (magic item), `item:longsword` (weapon), `custom:aa11` (custom), an uncatalogued id (unknown); tags read from `data/equipment_types.json` |
| A test gives wearable / not wearable for a backpack, a belt pouch, a bandolier, a rope and a potion, by the data rule | yes | case 3: true, true, true, false, false, with no container loads given (the tags answer), plus an outfit (true), a created item (false), a longsword (slot, false), and a created container the engine weighs (true). No item name is in `gearKind.ts` |
| The receipt has both commands and their outputs | yes | sections above |
| The rule reaches the screen | yes | case 5: `GearPanels` with the rule shows the carried outfit on Loadout; without it, it does not |

## Audits (`workflow-instruction.md §6`, on `origin/tranche-49...HEAD` at `b07ed38eac`)

1. Bundle-tag leaks: no output.
2. No-stub: no output.
3. Name guard: `name-terms: stdin 456 lines, 0 hits`, exit 0. (Against `origin/develop...` the guard prints 2 hits; both
   are in the E4.2 and E4.3 receipts already on `tranche-49`, `CODEX-65_cycle_receipt.md` and
   `CODEX-66_cycle_receipt.md`, not in this card's diff.)
4. Wired integration: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `GearScreen.tsx`, `gearKind.test.ts`, `gearKind.ts` (lane G: `gear*.ts`), the two inventory files, and
   this receipt and `progress.md`.

## Does not cover

- The join is by `itemId` = catalog key, or a legacy `item:` id by its normalized name. The backend's describe path
  also falls back to the resolved record's identity (`equipment_converted_resolve`); an id that only that fallback
  reaches gets `unknown` here. No test measures how many saved characters hold such ids.
- The kind rule is pinned to the Rust tag lists, not to `market_category_of`'s order: a reorder of that function on
  the Rust side would not turn this test red.
- The wearable rule over-includes non-worn containers (the ruling above). It was checked on CRB records only in the
  test; the selection counts above cover all PF records of the data file.
- SF and other rule-pack items are not in this catalog: they read `unknown`.
- No smoke run; no full `npm test`; no cargo.
