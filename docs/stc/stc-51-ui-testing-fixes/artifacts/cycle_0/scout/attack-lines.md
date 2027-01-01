# Scout record: the attack lines, the estoc, and the printed weapons

Cycle 0 of STC-51, 2026-12-27. Read-only pass: no build, no test and no app was run. Each claim has a status
(proven, likely, guess) and its evidence. The operator's samples are outside the repo: "the first sample (Skald 8 /
Shifter 1)" and "the second sample (Swashbuckler 10 / Gunslinger 1)". PCGen data is found through
`scripts/pcgen-oracle-pin.env`. Scope source: `docs/stc/stc-51-intake.md` (items 7, 8, 10, 12, 15).

## Findings: item 8 (every attack of a full attack)

1. **Proven.** The engine computes the whole full attack for every weapon line: one row per attack,
   `combat.weapon_iterative_attack.<line>.<n>`, up to 4 attacks, each 5 lower. Three producers call it; the hub then
   adds each copy's enhancement to every attack.
   Evidence: `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs:3271`, `:3177`;
   `src/rules_core/pilot_compute_corpus.rs:974`, `:1137`; `src/rules_core/damage_total.rs:2668`;
   `apps/desktop/src-tauri/src/character_hub.rs:3541`, `:3543`.
2. **Proven.** Where the set is cut to its first value. Screen, Weapons tab: the Attack cell shows only the first
   attack; the set is a separate small line under the row ("Full attack: ..."). Screen, Attack panel: Melee and Ranged
   are single numbers. Print, Weapons block: the Attack cell is the single attack and the set is a note line. Print,
   Attack block: Melee and Ranged already print the whole set. The weapon DTO carries no attack values; every attack
   number is read from explanation rows.
   Evidence: `apps/desktop/src/characterHub/weaponsTabModel.ts:213-214`;
   `apps/desktop/src/characterHub/CharacterSheet.tsx:902`, `:911-915`, `:4398`;
   `apps/desktop/src/characterHub/panels/CombatPanels.tsx:86-92`;
   `apps/desktop/src-tauri/src/print/blocks/gear.rs:79-81`, `:189`; `apps/desktop/src-tauri/src/print/blocks/core.rs:114-117`.
3. **Guess.** The "Full attack" and band lines do render for a default character (a screen-test row buys a rifle for a
   fighter 11 and expects them). So "Codex shows +20 only" is either the operator reading the Attack cell, or rows
   missing for the imported copy only. The sample was not loaded.
   Evidence: `apps/desktop/scripts/ui-smoke/spec.json:6413` (row `sheet-weapons-rifle-attacks-and-range-bands`).
4. **Proven.** The totals check cannot see item 8 on the second sample: it skips the weapon's total-hit line and reads
   only the per-attack lines, and the sample's export has none (only CRIT, DAMAGE, MULT, NAME and TOTALHIT, 4 each).
   Evidence: `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs:285-291`;
   `grep -a -E '^WEAPON\.[0-9]+\.' $HOME/workspace/outbox/codex/samples/parity/*.txt | sed 's/^[^:]*://; s/^WEAPON\.[0-9]*\.//; s/=.*//' | sort | uniq -c`.

## Findings: item 7 (range bands)

5. **Proven.** The increment comes from the weapon's rule record, with a base-item fallback. Bands exist only for a
   record tagged Firearm (5 bands, touch AC in band 1), Projectile (10) or Thrown (5). Rows:
   `combat.weapon_range_increment.<line>` and `combat.weapon_range_band.<line>.<n>`, whose detail opens with every
   attack at that band. The DTO carries only the increment. The samples' ranged weapons have records with a range.
   Evidence: `src/rules_core/damage_total.rs:2430-2438`, `:2458`, `:2482-2565`; `character_hub.rs:1206`, `:1296-1299`;
   `data/sheet_rules/ultimate_combat/equipment/pistol_dragon.json`; `data/corpus/ultimate_combat/equipment/rifle_pepperbox.json`;
   `data/sheet_rules/core_rulebook/equipment/light_crossbow_base.json`.
6. **Proven.** Screen and print already show the bands, as "Band N (<reach>): <all attacks>" notes under the row. The
   ruled form differs ("20 ft. +18, 40 ft. +16"). The words change; no engine number changes (the band row's value is
   already the first attack at that band).
   Evidence: `CharacterSheet.tsx:916-925`; `weaponsTabModel.ts:216-221`; `print/blocks/gear.rs:94-102`; `damage_total.rs:2534`.

## Findings: item 10 (the estoc)

7. **Proven.** The engine does not apply the estoc's chain. No Rust file outside the ingest tests reads the
   wield-category token, and the equipmods reader leaves it out on purpose. The estoc's rule record holds the chain,
   but the variable it tests has no contributions: PCGen sets it in an internal line the corpus does not hold. The
   wield category comes from the record alone (two-handed), so Strength on damage is x1.5 and every one-handed-only
   damage rule (Slashing Grace) is refused.
   Evidence: `grep -rn 'WIELDCATEGORY' src crates apps/desktop/src-tauri/src --include='*.rs'`;
   `src/rules_core/equipment_effects/equipmods.rs:63`; `data/sheet_rules/melee_tactics_toolbox/equipment/estoc.json`;
   `data/sheet_rules/_vars/v301df8b0e15a7971.json`; `damage_total.rs:396`, `:618`, `:1624`, `:418-424`.
8. **Likely.** The same mechanism (a `<Weapon>ExoticUse` variable set by the feat) covers 4 variables in the pinned
   PCGen data: bastard sword, dwarven waraxe, katana, estoc. 18 corpus weapon records carry such a chain (hand count
   from a printed list; recount with a walk of `data/corpus/*/equipment`). One generic rule fixes all of them.
   Evidence: `grep -rha 'BONUS:VAR|[A-Za-z]*ExoticUse' $PCGEN_REPO_DIR/data/pathfinder | grep -o 'BONUS:VAR|[A-Za-z]*ExoticUse|[^\t]*' | sort | uniq -c`.
9. **Likely.** On attack the engine is too generous with the estoc today: Weapon Finesse applies without the exotic
   feat (the record's type holds "Finesseable"), and Swashbuckler Finesse reaches it for every swashbuckler (with no
   wield category given, the check reads the type word "OneHanded", which the estoc's type holds beside "TwoHanded").
   Evidence: `feat_pillar_and_pool_aggregation.rs:3472-3487`; `damage_total.rs:1840-1850`, `:1674-1685`;
   `data/corpus/melee_tactics_toolbox/equipment/estoc.json`.
10. **Proven.** Estoc is not in the feat's weapon list. Every weapon chooser feat gets one list: the 106 rows of the
    core weapon table. Non-core weapons are missing, and the list is not filtered by feat. PCGen's own choose lines
    are per feat; the Codex Slashing Grace record holds no choose token.
    Evidence: `apps/desktop/src-tauri/src/feat_catalog.rs:1373-1395`;
    `python3 -c "import json;d=json.load(open('data/rules_tables/crb/weapon_tables/WEAPON_TABLE.json'));print(len(d['rows']), any(r['key']=='Estoc' for r in d['rows']))"` -> `106 False`;
    `CharacterSheet.tsx:4143-4147`.
11. **Proven.** Is the pick forced? The sheet's Add Feat path forces it. The level-up feat pick saves a chooser feat
    with no target, and the backend guard accepts that. Neither checks that a target is one the feat may take.
    Evidence: `CharacterSheet.tsx:3298-3322`, `:3045-3077`; `character_hub.rs:6104`.
12. **Proven.** The import carries the file's `APPLIEDTO:Estoc` into the engine's pick, and the same for Slashing
    Grace. Evidence: `crates/codex-ingest/src/pcg_import/map.rs:1353-1383`.
13. **Likely.** Where the rule "Slashing Grace may pick Estoc only with Exotic Weapon Proficiency (Estoc)" belongs:
    in the per-feat weapon list the backend builds, and in the add-feat guard. The damage half may need no new rule:
    the Slashing Grace entry (chosen by feat, one-handed) already puts Dexterity in place of Strength once the target
    names the estoc and the effective wield is not two-handed. The named Codex rule goes in the package's decisions
    file, plus a `codex-rule` row kind in the totals check, which knows only `ruled` today.
    Evidence: `damage_total.rs:1443-1452`, `:1622-1626`, `:1655-1659`; `pcg_import_parity_desktop.rs:73-74`.

## Findings: items 12 and 15 (the printed weapons)

14. **Proven.** Page 1 has one Weapons block with every weapon row, in hand first, then carried, then Unarmed; the
    frame's overflow moves its tail to page 2 as "Weapons (continued)". "Equipped" in the data is the row's `in_hand`
    flag: true for equipped copies, Unarmed, and natural or class-feature attacks. Carried rows have it false. A Not
    Carried weapon has no row at all. In the second sample the named sword is in the primary hand; the rifle and the
    cane sword pistol are carried.
    Evidence: `apps/desktop/src-tauri/src/print/blocks/gear.rs:165-211`; `apps/desktop/src-tauri/src/print/layout/pf1e.rs:34`;
    `apps/desktop/src-tauri/resources/print/frame.typ:57`, `:107-132`; `character_hub.rs:1211-1218`;
    `damage_total.rs:1242-1243`, `:1323`; `src/rules_core/body_slots.rs:262-263`; `grep -a '^EQUIPSET' <second sample>`.
15. **Proven.** Box widths. Attack block: each value box is 1.1 cm wide, 11 pt bold. Weapons block: the Attack column
    is 0.95 cm at 8.5 pt and holds the single attack today. The print golden test catches compiler warnings, but a
    string wider than a fixed box gives none; no test checks fit. Fit can be reported through the look's metadata.
    Evidence: `apps/desktop/src-tauri/resources/print/looks/attack.typ:9`, `:30`, `:42`;
    `apps/desktop/src-tauri/resources/print/looks/weapons.typ:33`; `apps/desktop/src-tauri/src/print/print_golden.rs:9-20`;
    `apps/desktop/src-tauri/src/print/typst.rs:251`.

## Intake corrections

1. Item 8: the engine does compute every attack and the Weapons tab prints them as a "Full attack:" line. What shows
   only the first value is the Attack cell and the Attack panel's tiles. Whether the imported sample's rows are also
   missing was not looked up.
2. Items 7 and 8 note: the totals check is blind to the full attack as well as to the range on the second sample.
3. Item 10 "not looked up" answers: the sheet's Add Feat path forces the pick; the level-up pick and the backend guard
   do not; Estoc is not in the list; the import does carry the pick. So "if it's in there already, that's fine" does
   not hold.
4. Item 10 says the fault is in PCGen, not a missing record. Codex has the same gap: the switching variable has no
   contributions, and no engine code reads the wield-category chain. The gap covers three more weapons.
5. Item 10 reads as if the estoc gets no finesse today. It gets more than its text allows. What is missing is the
   one-handed damage: Strength is x1.5 and Slashing Grace is refused.
6. Item 12 note calls a weapon on the mule "other", to print on page 2. A Not Carried weapon has no engine row, and an
   existing test asserts it is not on the Weapons block (`print_pf_blocks.rs:2757`). Printing it needs a ruling.

## Unknowns

- Whether the second sample's imported sword and carried firearms have iterative-attack and range-band rows at all.
- Not ruled: how many bands go on one line (a projectile weapon has 10), and whether the full attack prints once
  beside the bands (the lead's default).
- Not ruled: what "page 2" means when the Abilities and Feats section is not ticked; whether Not Carried weapons
  print on page 2 by name or not at all.
- Whether the generic one-hand rule may cover the bastard sword, katana and dwarven waraxe, or must stop at the estoc.
- Whether "finesse only with the exotic feat" should also take Weapon Finesse away from an estoc held without it.
  The record's text says yes; Codex today and PCGen both allow it.
- Where the per-feat weapon list's rules live: PCGen's choose lines are not in the Codex feat records.
