---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
date: 2026-12-03
board: local-file ./kanban.md
status: planning — every card `todo` at authoring
---

# STC-45 Kanban

One row per card of `epic-breakdown.md`. The dispatched agent that closes a card edits that card's row in its own
closing commit; a row moves to `complete` only with its receipt path and commit SHA in the last column.

**Status vocabulary:** `todo` · `in-progress` · `complete` · `partial` (blocks closure) · `blocked-escalated` (an
operator ruling is needed; pauses the card and its dependants; blocks closure) · `declined` (premise refuted or a
dependency is not complete; re-dispatched after the lead's correction).

**Column order is load-bearing:** the closure scan reads ID as awk field `$2`, Tier as `$4`, Status as `$5`.
**`Depends on` is load-bearing:** the script dispatches a card only when every dependency is `complete`.
**Tier** is the `model` the script sets (`fable`, `opus`, `sonnet`); `lead` is never dispatched as work.
**Cargo:** `no`, `1` (one slot), or `all` (all three slots). **Gate:** the tokens the card holds, of `gate`
(`scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**`), `hub` (`character_hub.rs`),
`sheet` (`CharacterSheet.tsx`); `—` = none.

| ID | Card | Tier | Status | Depends on | Lane | Cargo | Gate | Run | Receipt / SHA |
|---|---|---|---|---|---|---|---|---|---|
| C0 | Launch: pre-launch list, placeholder gate, the run script | lead | complete | — | main | no | — | A | `artifacts/cycle_0/C0_cycle_receipt.md` / `ae2e264204` |
| C1 | Version 0.45.0, the release pointer, interim notes | sonnet | complete | C0 | main | no | — | A | `artifacts/cycle_0/C1_cycle_receipt.md` |
| C2 | The "retire in 0.46" markers say 0.47 | sonnet | complete | E0.MC | main | no | — | A | |
| C3 | The test guest is the fast lane: one door for tests, guest first | opus | complete | C2 | main | 1 | gate | A | `artifacts/cycle_0/C3_cycle_receipt.md` |
| C4 | The 0.45 bump reaches the publish stamp, the version test and the label fixtures; the slow list check joins the quick set | sonnet | complete | C1 | main | 1 | gate | A | `artifacts/cycle_0/C4_cycle_receipt.md` |
| C5 | The smoke runner fails a row whose native folder pick lands outside the run's data root | opus | complete | — | main | 1 | — | B | `artifacts/epic_c/C5_cycle_receipt.md` |
| E0.1 | The wait helper | sonnet | complete | C0 | main | no | — | A | `artifacts/epic_0/E0.1_cycle_receipt.md` / `d9e82cd30b` |
| E0.2 | The busy mark in timing | sonnet | complete | E0.1 | main | no | — | A | `artifacts/epic_0/E0.2_cycle_receipt.md` / `413934bd06` |
| E0.3 | The run script reads the board; closure list first; receipt scope | opus | complete | E0.2 | main | no | — | A | `artifacts/epic_0/E0.3_cycle_receipt.md` / `b615b62e45` |
| E0.4 | The six stale baseline values | sonnet | complete | E0.3 | main | all | gate | A | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| E0.5 | The book census | opus | complete | C0 | import | no | — | A | `artifacts/epic_0/E0.5_cycle_receipt.md` / `7c190587e6` |
| E0.6 | The class spell list census | opus | complete | C0 | engine | no | — | A | `artifacts/epic_0/E0.6_cycle_receipt.md` / `499deb4a8b` |
| E0.7 | The multiclass member census | opus | complete | E0.6 | engine | 1 | — | A | `artifacts/epic_0/E0.7_cycle_receipt.md` / `f65f252dba` |
| E0.8 | The `.pcg` line census | opus | complete | E0.5 | import | no | — | A | `artifacts/epic_0/E0.8_cycle_receipt.md` / `99115cd8c5` |
| E0.9 | The equipment name census | opus | complete | E0.8 | import | no | — | A | `artifacts/epic_0/E0.9_cycle_receipt.md` / `b843a0e4d7` |
| E0.10 | Re-run the class-feature census; the table of counted things | opus | complete | E0.7 | engine | 1 | — | A | `artifacts/epic_0/E0.10_cycle_receipt.md` / `01d3387bd2` |
| E0.P | The run plan | opus | complete | E0.4, E0.9, E0.10 | main | no | — | A | `artifacts/epic_0/E0.P_cycle_receipt.md` / `a64da29eaf` |
| E0.MC | Merge check for Epic 0 | fable | complete | E0.P, C4 | main | all | — | A | `artifacts/epic_0/E0.MC_cycle_receipt.md` (attempt 2: every stage but `slow`, 50 of 50 at `09a51b70b5`; attempt 1 `blocked-escalated`, cleared by C4) |
| E1.1 | PCGen exports every printed value; a PDF per character | opus | complete | C0 | tests | no | — | A | `artifacts/epic_1/E1.1_cycle_receipt.md` / `d5f4415be2` |
| E1.2 | The comparison compares every value and only goes down | fable | complete | E1.1 | tests | 1 | — | A | `artifacts/epic_1/E1.2_cycle_receipt.md` / `6ac463850b` |
| E1.3 | The builds: one per class, real play, slots filled | opus | complete | E1.2 | tests | no | — | A | `artifacts/epic_1/E1.3_cycle_receipt.md` / `741153427b` |
| E1.4 | Make the characters in PCGen | opus | complete | E1.3 | tests | all | — | A | `artifacts/epic_1/E1.4_cycle_receipt.md` / `e4005af0de` |
| E1.5 | Drizzt Do'Urden in PCGen | opus | complete | E1.4 | tests | no | — | A | `artifacts/epic_1/E1.5_cycle_receipt.md` / `402a303ac9` |
| E1.6 | The local samples check | opus | complete | E1.5 | tests | 1 | — | A | `artifacts/epic_1/E1.6_cycle_receipt.md` / `595b5a6fdd` |
| E1.7 | The baseline difference table | fable | complete | E1.6, E0.9 | tests | 1 | — | A | `artifacts/epic_1/E1.7_cycle_receipt.md` / `325c0fa0db` |
| E1.MC | Merge check for Epic 1; closes Run A | fable | complete | E1.7, E0.MC | tests | all | — | A | `artifacts/epic_1/E1.MC_cycle_receipt.md` (the full gate with `slow`, 51 of 51 stages at `0b57427b47`; G-E1 8 of 8 rows, the second as corrected) |
| E2.1 | A redacted identifier keeps a neutral name | fable | complete | E0.10 | engine | 1 | — | B | `artifacts/epic_2/E2.1_cycle_receipt.md` / `defc4ad53d` |
| E2.2 | The converter and the readers accept the neutral name | opus | complete | E2.1 | engine | 1 | — | B | `artifacts/epic_2/E2.2_cycle_receipt.md` / `78e67832eb` + (this commit) |
| E2.3 | The seven converter sites | opus | complete | E2.2 | engine | 1 | — | B | `artifacts/epic_2/E2.3_cycle_receipt.md` / `f9d2dcde4f` + (this commit) |
| E2.4 | The six engine-gate sites | opus | complete | E2.3 | engine | 1 | — | B | `artifacts/epic_2/E2.4_cycle_receipt.md` / `dc214ddf8c`, `3075f3658e`; closed by the lead on 5 of 6 sites (`decisions.md §12` D-26); Andoren Falconry goes to E2.11 |
| E2.5 | Custom tab adds for feats and ability pools | opus | complete | E2.4 | engine | 1 | hub | B | `artifacts/epic_2/E2.5_cycle_receipt.md` / `7b3c55582a` |
| E2.6 | Spells and skill points are policed in the backend | opus | complete | E2.5 | engine | 1 | hub | B | `artifacts/epic_2/E2.6_cycle_receipt.md` / `aa5cf53aa7` |
| E2.7 | The note prints on the math sheet | opus | complete | E2.6 | engine | 1 | — | B | `artifacts/epic_2/E2.7_cycle_receipt.md` / `b76e7f495e` |
| E2.8 | Remove the two count switches; old files load | fable | complete | E2.12, E5.4, E8.3 | engine | 1 | hub, sheet | B | `artifacts/epic_2/E2.8_cycle_receipt.md` / `a655a53662`, `ccd68a17df` (the acceptance count 28 → 0; `OVERRIDE_TOGGLES` 12 → 10; a `ledger.json` row under an old switch is left out on read, the pick stays and the sheet says one over (D-2); desktop 1564 passed, frontend 230/230) |
| E2.9 | A repeatable pick counts once per copy | opus | complete | E2.7 | engine | 1 | — | B | `artifacts/epic_2/E2.9_cycle_receipt.md` / `8f177b5d97` (a repeatable record picked twice is held twice: Var contributions, count gates and pool grants per copy; Resonant Power reachable, census reachable 732 → 733, its `E2.9` entry gone; MULT:YES not repeatable 0 of 2476; `STACK` not carried, ruling in the receipt) |
| E2.10 | A repeatable pick shows its count | opus | complete | E2.9 | engine | 1 | — | B | `artifacts/epic_2/E2.10_cycle_receipt.md` / `bcd3a34321` (a repeatable pick held twice is one Selected row reading `x2` with `Add another` and a one-copy `Remove`; the engine serves `repeatable` per option; the printed Chosen Abilities list prints `x2`; smoke 2 of 2 green; root 8767 / desktop 1547 passed) |
| E2.11 | The Monk's vow gate is converted; the unreachable-card list leaves | opus | complete | E2.10 | engine | 1 | — | B | `artifacts/epic_2/E2.11_cycle_receipt.md` / `1c8ae58ede` (a bare `CATEGORY:Internal` row an automatic grant names converts as an `internal_flag` rule: Allow Vows, a Vow Monk picks a vow; Pathfinder `FOLLOWER:` rows convert, 1449 of 1786: Andoren Falconry granted, `printed rule`; census unreachable 2 → 0; `UNREACHABLE_CARDS` removed; data in place from maps, `--check` PASS both systems; root 8768 / desktop 1547 passed) |
| E2.12 | The known count for the ten casters no engine rule polices | opus | complete | E2.11 | engine | 1 | — | B | `artifacts/epic_2/E2.12_cycle_receipt.md` / `de48cb1b1a` (attempt 3, r9: blocked-escalated, operator ruling needed: the 4 are host-only classes in the oracle (naga race, creature kit, Investigator archetype), so E2.13 as written needs a fabricated chassis; options in the receipt; attempt 2, r9: 7 class lists written to `data/rules_tables/` by script from a 3651-row map; the 3 bestiary casters read Sorcerer + Cleric; the known-count rule refuses one past the table for all 10 and a `spells_known` grant lifts it (engine test, 10 of 10); the hub path passes for 6 of 10; guardian_naga, spirit_naga, sorcerer_cleric_arcane, psychic_detective reach no class chassis, so the hub refuses every change: E2.13; root 8786 / desktop 1548 passed); closed by the lead (`decisions.md §12` D-28): engine 10 of 10, hub 6 of 10, the other 4 are E2.13's |
| E2.13 | A class chassis for the four tabled casters the hub cannot hold | opus | complete | E2.11 | engine | 1 | — | B | `artifacts/epic_2/E2.13_cycle_receipt.md` / `44abf227fa` (re-scoped by D-28 to the Psychic Detective by the Investigator archetype path: the known-count rule reads a held record's `SpellcastingLevels` rule, so an Investigator 1 with the archetype is held to the Psychic Detective table; hub test 7 of 10; Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane) wait on the operator; root 8787 / desktop 1548 passed) |
| E2.MC | Merge check for Epic 2 | fable | complete | E2.8, E2.13 | engine | all | — | B | `artifacts/epic_2/E2.MC_cycle_receipt.md` / the receipt commit (G-E2 7 of 7 rows; the full gate 51 of 51 stages at `61b2d70b4a` on a fresh guest test-01; 2 of 2 pick-twice smoke rows) |
| E3.1 | Drop keeps contents; Discard asks | opus | complete | C0 | gear | 1 | hub | B | `artifacts/epic_3/E3.1_cycle_receipt.md` / `580d1d9ddc` |
| E3.2 | An emptied container joins its stack | opus | complete | E3.1 | gear | 1 | hub | B | `artifacts/epic_3/E3.2_cycle_receipt.md` / `7a04e095a6` (already true: the test passes on the unchanged code) |
| E3.3 | Iterative attacks | opus | complete | E3.2 | gear | 1 | — | B | `artifacts/epic_3/E3.3_cycle_receipt.md` / `1187538a91` (discovered E3.9: the desktop `+N` on each iterative row) |
| E3.4 | The damage ability can change | opus | complete | E3.3 | gear | 1 | — | B | `artifacts/epic_3/E3.4_cycle_receipt.md` / `9bcdcec998` (attempt 2: census 68 rules: 14 applied, 15 not a weapon roll, 39 not applied — 10 attack (E3.11), 3 bows + 24 no weapon row need `hub`, 2 mythic need an input; ruling asked in progress.md Open blockers) |
| E3.5 | The critical range | opus | complete | E3.4 | gear | 1 | — | B | `artifacts/epic_3/E3.5_cycle_receipt.md` / `f69afa4291` (Improved Critical, its Swashbuckler Weapon Training benefit and keen double every weapon's threat range once; 25 differences closed, count 10818 → 10794) |
| E3.6 | Range bands and firearm lines | opus | complete | E3.5 | gear | 1 | — | B | `artifacts/epic_3/E3.6_cycle_receipt.md` / `52de0027fb` (range increment, band, misfire and capacity rows; 48 of 69 `Firearm` records carry misfire and capacity, 21 named with their PCGen line; 46 range differences closed, count 10794 → 10751; discovered E3.14, E3.15) |
| E3.9 | A weapon's +N and copy rows reach each iterative attack | opus | complete | E3.6 | gear | 1 | hub | B | `artifacts/epic_3/E3.9_cycle_receipt.md` / `5e160a502b` (the +N, masterwork and size terms reach each iterative and range-band row; a copy files its own beside its copy row) |
| E3.10 | The two slow tests that count a weapon's engine rows follow the iterative attack rows | opus | complete | E3.3 | gear | 1 | hub | B | `artifacts/epic_3/E3.10_cycle_receipt.md` / `85a0fe2281` (`0c74b5189d` before the push rebase; the print test was already green: `f69afa4291`) |
| E3.11 | The attack ability can change | opus | complete | E3.4 | gear | 1 | — | B | `artifacts/epic_3/E3.11_cycle_receipt.md` / `2a59185a3b` (census `open: the attack ability` 11 → 0: 10 rules + Dervish Dance's attack half in `ATTACK_ABILITY_RULES`, and Swashbuckler Weapon Training's attack half; the swashbuckler 10 / fighter 1 Slashing Grace masterwork longsword reads +20) |
| E3.12 | Class features, mythic feats and bows change the damage ability | opus | complete | E3.11 | gear | 1 | hub | B | `artifacts/epic_3/E3.12_cycle_receipt.md` / `718d644e2c` (census `open:` 5 → 0 of 68: Composite Bow Strength Rating, Bowstr and Adaptive applied (the copy's `EQMOD BOWSTR|n` through the hub; a composite longbow (+2) with Strength +4 reads `1d8+2`); the 2 mythic rows `no input holds it` with the mechanism and a test of its premise; discovered E3.16; root 8788 / desktop 1548 passed) |
| E3.13 | Attacks with no weapon row get one | opus | complete | E3.12 | gear | 1 | hub | B | `artifacts/epic_3/E3.13_cycle_receipt.md` / `790dfa09ce` (attempt 2, r5: census `no weapon row` 9 → 1 of 68: kinetic blast (Con; Int for Dark Elementalist, Wis for Psychokineticist), Dragon Bite, Shifter Claw and Prehensile Hair get granted weapon rows (`damage_total::class_feature_attacks`, attack row + damage total); Mind Blade Finesse and Focused Offense applied as attack rules on a carried mind blade / melee weapon; 1 left: Hand of the Acolyte, a held weapon's thrown line = E3.14's card, which waits on this one: ruling asked in progress.md Open blockers; root 8802 / desktop 1557 passed; attempt 1: `5433af02fd`, 24 → 9); closed by the lead (D-29): 8 of 9 rows; Hand of the Acolyte is E3.14's |
| E3.14 | A thrown weapon's second line | opus | complete | E3.13 | gear | 1 | hub | B | `artifacts/epic_3/E3.14_cycle_receipt.md` / `1941ead223` (r11: a Melee+Thrown weapon gets a `<weapon>thrown` line, Dexterity, full attack, threat, range and bands, damage total in the hub; the melee line's range 0; Hand of the Acolyte line for a Magic domain (Wisdom, 30 ft.); `thrown-weapon-line` 207 → 0 rows: 12 equal, 195 to other mechanisms; differences 10751 → 10739; census `no weapon row` 1 → 0 of 68; root 8804 / desktop 1556 + 1 helper fix, slow comparison and print 14/14) |
| E3.15 | Two weapons in hand: the attack of each | opus | complete | E3.14 | gear | 1 | hub | B | `artifacts/epic_3/E3.15_cycle_receipt.md` / `dff82d5060` (r12: the gunslinger's off-hand masterwork pistol is a copy with no attack row of its own, so the hub built no two-weapon rows; the lookup falls back to the kind's row; an off-hand weapon is light only for a wielder at least its size; the comparison reads each hand's two-weapon row as that weapon's line, as PCGen prints it; PCGen's pistol terms: base, Dex, size, Bracers +1, +1, -2 mis-sized, -6; `firearm-attack` 1 -> 0 and `two-weapon-penalty-not-in-the-weapon-row` 5 -> 0 (both deleted); 6 rows leave, 3 enter `weapon-attack-total` (Bracers' +1, ninja's Weapon Finesse, shifter's gauntlet); differences 10739 -> 10736; root 8805 / desktop 1560 passed, comparison and print 14/14) |
| E3.16 | A bow's Strength penalty and a composite bow's -2 attack | opus | complete | E3.15 | gear | 1 | hub | B | `artifacts/epic_3/E3.16_cycle_receipt.md` / `a42ae5eb34` (r12: a bow whose WIELD adds no Strength takes a Strength penalty on damage (`Bow: Strength penalty -1`: a longbow, Strength -1, reads `1d8-1`), a sling its whole Strength (its record's `DAMAGE|STR`); a composite bow rated over its wielder's Strength is -2 on its attack row, named (`damage_total::composite_bow_attack_penalty`, through the hub's copy facts); the census's `Composite Bow Strength Rating` and `Bowstr` rows name the attack half; pf_Rogue `weapon.sling.damage` closed, differences 10736 -> 10735; root 8811 / desktop plain green, comparison gates green after the list update) |
| E3.17 | A firearm's misfire the pinned data states as `FUMBLERANGE` | opus | complete | E3.6 | gear | 1 | — | B | `artifacts/epic_3/E3.17_cycle_receipt.md` / `ec8ea70b65` (r13: `FUMBLERANGE` is a `Firearm` record's misfire where no `SPROP` states one, in the converter and the script; 4 Inner Sea World Guide records written from the map; 48 → 52 of 69 `Firearm` records carry both lines; the print reads `Misfire 1 · Capacity 1` under the Pistol; census: 167 pinned lines in 9 files hold the token, 71 `Firearm`, 4 in a converted book; `--check` FAIL only on E8.12's 33, none a firearm) |
| E3.18 | The slow carried-item test follows a carried weapon's thrown line | opus | complete | E3.14 | gear | 1 | hub | B | `artifacts/epic_3/E3.18_cycle_receipt.md` / `44697bd0c3` (r13: the hub was wrong, not the helper: a weapon in the pack gets its thrown and Hand of the Acolyte damage totals as carried rows, `damage with the carried Dagger (Thrown)` closed by the carried-row note its attack rows already carry; slow desktop tier 276 -> 277 of 277; desktop 1578 passed on guest test-02; new test `thrown_damage_total_of_a_carried_dagger_reads_as_carried`) |
| E3.7 | The Weapons tab shows them | opus | complete | E3.9 | gear | 1 | sheet | B | `artifacts/epic_3/E3.7_cycle_receipt.md` / `06e5ea4e5a` (the to-hit, full attack, range, band table and misfire/capacity read from the engine rows; UI smoke: a Fighter 11's rifle reads +9/+4/-1, band 2 +7/+2/-3) |
| E3.8 | The printed sheet shows them | opus | complete | E3.7 | gear | 1 | — | B | `artifacts/epic_3/E3.8_cycle_receipt.md` / `0663061c36` (each weapon line prints its full attack, band table and misfire/capacity from the engine rows; print_pf_blocks 87/87; PDF read: a Swashbuckler 10 / Gunslinger 1 pistol +12/+7/+2, band 2 +10/+5/+0, rifle Misfire 1-2 · Capacity 4) |
| E3.MC | Merge check for Epic 3 | fable | partial | E3.8, E3.10, E3.13, E3.16, E3.17, E3.18, E8.12 | gear | all | — | B | `artifacts/epic_3/E3.MC_cycle_receipt.md` (r12 attempt 1: the full gate at `14a8a7f16f` is red in 4 of 51 stages: the slow list, the slow tier, the corpus sweep and the rule package check; 1 slow test of this epic is red since E3.14; 4 firearm records print no misfire the pinned data states; G-E3's named tests, 5 of 5 smoke rows and the printed weapon block read; discovered E3.17, E3.18, E8.12) |
| E4.1 | Class spell lists from every book | opus | todo | E2.MC, E3.MC | import | 1 | — | C | |
| E4.2 | Every class mix | opus | todo | E4.1 | import | 1 | — | C | |
| E4.3 | The worn-items refusal | opus | todo | E4.2 | import | 1 | — | C | |
| E4.4 | The import leaves out what the engine refuses, and lists it | fable | todo | E4.3 | import | 1 | hub | C | |
| E4.5 | The report prompt | opus | todo | E4.4 | import | 1 | — | C | |
| E4.6 | Languages, biography and notes in their own fields | opus | todo | E4.5 | import | 1 | — | C | |
| E4.7 | Wrong record names | opus | todo | E4.6 | import | 1 | — | C | |
| E4.8 | Item matching | opus | todo | E4.7 | import | 1 | — | C | |
| E4.9 | A player's own item keeps its numbers | opus | todo | E4.8 | import | 1 | — | C | |
| E4.10 | The path for a new Pathfinder book | fable | todo | E4.9 | import | 1 | — | C | |
| E4.11 | Adventurer's Armory 2 and Melee Tactics Toolbox | opus | todo | E4.10 | import | 1 | — | C | |
| E4.12 | Drizzt is a starter character | opus | todo | E4.11 | import | 1 | hub | C | |
| E4.13a | The comparison reads the engine rows it skips (656 rows of the table) | opus | todo | E4.12 | import | 1 | — | C | |
| E4.13b | A skill's parts are engine rows (4268 rows of the table) | opus | todo | E4.13a | import | 1 | — | C | |
| E4.13c | The parts of the totals are engine rows (638 rows of the table) | opus | todo | E4.13b | import | 1 | — | C | |
| E4.13d | Armour and shield lines, the check penalty and the speed in armour (658 rows of the table) | opus | todo | E4.13c | import | 1 | — | C | |
| E4.13e | Weights and the load (1305 rows of the table) | opus | todo | E4.13d | import | 1 | — | C | |
| E4.13f | A weapon row names the item (686 rows of the table) | opus | todo | E4.13e | import | 1 | — | C | |
| E4.13g | Special abilities and granted feats the sheet lacks (488 rows of the table) | opus | todo | E4.13f | import | 1 | — | C | |
| E4.13h | Casting numbers with no engine row (360 rows of the table) | opus | todo | E4.13g | import | 1 | — | C | |
| E4.13i | Races: Tiefling, Aasimar, darkvision, spell-like abilities (178 rows of the table) | opus | todo | E4.13h | import | 1 | — | C | |
| E4.13j | Worn items the totals miss (76 rows of the table) | opus | todo | E4.13i | import | 1 | — | C | |
| E4.13k | Class numbers (49 rows of the table) | opus | todo | E4.13j | import | 1 | — | C | |
| E4.13l | The two refused files (441 rows of the table) | opus | todo | E4.13k | import | 1 | — | C | |
| E4.13m | Starfinder names, bulk and credits (30 rows of the table) | opus | todo | E4.13l | import | 1 | — | C | |
| E4.13n | The operator's rulings on the rule differences (112 rows of the table) | opus | todo | E4.13m | import | 1 | — | C | |
| E4.13 | Clear the difference table | opus | todo | E4.13n | import | 1 | — | C | |
| E4.MC | Merge check for Epic 4 | fable | todo | E4.13 | import | all | — | C | |
| E5.1 | The editor and its round trip | opus | complete | C0 | editor | no | — | B | `artifacts/epic_5/E5.1_cycle_receipt.md` / `8a7cd448fa` |
| E5.2 | Wikilinks, image drop, autosave, the limit | opus | complete | E5.1 | editor | no | — | B | `artifacts/epic_5/E5.2_cycle_receipt.md` / `02c88dad8e` |
| E5.3 | The campaign tabs use it | opus | complete | E5.2 | editor | 1 | — | B | `artifacts/epic_5/E5.3_cycle_receipt.md` / `3d330e24a7`, `1d3b5d0cdb` |
| E5.4 | The text boxes use it | opus | complete | E5.3 | editor | 1 | sheet | B | `artifacts/epic_5/E5.4_cycle_receipt.md` / `09a2404679`, `a8d7c9e8ba` |
| E5.5 | CodeMirror leaves | opus | complete | E5.4 | editor | no | — | B | `artifacts/epic_5/E5.5_cycle_receipt.md` / `3e98d80335` |
| E5.6 | The printed sheet renders Markdown | opus | complete | E5.5 | editor | 1 | — | B | `artifacts/epic_5/E5.6_cycle_receipt.md` / `d9e9692913` |
| E5.7 | The Custom record description and the GM's rest text print their Markdown | opus | complete | E5.6 | editor | 1 | — | B | `artifacts/epic_5/E5.7_cycle_receipt.md` / `32558f6a72` |
| E5.MC | Merge check for Epic 5 | fable | complete | E5.6, E5.7 | editor | all | — | B | `artifacts/epic_5/E5.MC_cycle_receipt.md` / `0c05bbd5a5` (attempt 1 `declined`: E5.7 was `todo`) |
| E6.1 | The Starfinder choice census | opus | complete | C0 | systems | 1 | — | C | `artifacts/epic_6/E6.1_cycle_receipt.md` / `6a9e3adce6` |
| E6.2 | The ability code takes a game system | fable | complete | E6.1, E2.MC | systems | 1 | — | C | `artifacts/epic_6/E6.2_cycle_receipt.md` / `c5cb565faa` |
| E6.3 | The Starfinder Abilities tab | opus | complete | E6.2 | systems | 1 | — | C | `artifacts/epic_6/E6.3_cycle_receipt.md` / `2833b4b736` |
| E6.4 | Starfinder picks can be made and changed, with gates and counts | opus | partial | E6.3 | systems | 1 | — | C | `artifacts/epic_6/E6.4_cycle_receipt.md` / `7f66164bf0`, `5ad2494107`, `409745ad3f`, `8f5c23885d`, `d7c761cf20`, `55f0b03bea`, `6896a61271` |
| E6.5 | Starfinder skill ranks | opus | todo | E6.4 | systems | 1 | — | C | |
| E6.MC | Merge check for Epic 6 | fable | todo | E6.5 | systems | all | — | C | |
| E8.1 | What the spell surfaces show today | opus | complete | C0 | spells | 1 | — | B | `artifacts/epic_8/E8.1_cycle_receipt.md` / `2464d2e0ad` |
| E8.2 | The add-spell window filters | opus | complete | E8.1 | spells | 1 | — | B | `artifacts/epic_8/E8.2_cycle_receipt.md` / `3e3cae5790` (level + school `7b63811fa5`; domain `3e3cae5790`) |
| E8.3 | The Spells tab: a section per level, component codes | opus | complete | E8.2, E2.1, E3.6 | spells | 1 | sheet | B | `artifacts/epic_8/E8.3_cycle_receipt.md` / `810ccc57f6` (a section per spell level with known N of M; codes from the converted rule's Components line: 2481 served rows, 36 without, each with no COMPS on its PCGen line; census E8.3 rows 3 -> 0; a COMPS-only data write reverted: it would replace the PCGen row in 480 converted rules) |
| E8.4 | Spellbook casters: two buttons, per-day numbers, a spell not yet castable | opus | complete | E8.3, E2.6 | spells | 1 | sheet | B | `artifacts/epic_8/E8.4_cycle_receipt.md` / `fff63d4d51` (Add to spellbook (castable levels, N of M left) and Copy from a spellbook; per-day and book-room lines per level; each spellbook spell's way in from the level history; a spell not castable yet marked; wizard + magus tests; census E8.4 rows 6 -> 0; desktop 1558 passed, 0 failed) |
| E8.5 | Item spells | opus | complete | E8.4 | spells | 1 | sheet | B | `artifacts/epic_8/E8.5_cycle_receipt.md` / `c580026cbd` (an equipped item's spells are engine rows `item_spell.*`, listed verbatim in the Spells tab's Items section; converter settles item_spells; 36 records fixed by map file; item-spell rows stating uses 1615 of 1615, was 503 of 1614; census E8.5 gaps 1615 -> 0; UI smoke row green; root 8806 + desktop 1560 passed, 1 invariant test updated and re-run green; frontend 231/231) |
| E8.6 | The printed spell page | opus | complete | E8.5 | spells | 1 | — | B | `artifacts/epic_8/E8.6_cycle_receipt.md` / `e5987838c5` (per level the engine's per day and that many tick boxes; a caster who knows spells prints `N of M / P` from the engine's spells-known row; each spell's component codes; "Spells from items" prints each `item_spell` row verbatim with a tick box per daily use; a spontaneous caster's save DC now reaches its level line; census E8.6 rows 2 -> 0; desktop 1560 passed, 0 failed) |
| E8.7 | Casting rows the surfaces miss for five held casters | opus | complete | E8.1 | spells | 1 | — | B | `artifacts/epic_8/E8.7_cycle_receipt.md` / `02894fc3ac` |
| E8.8 | Casting rows for the 17 casters the engine emits none for | opus | complete | E8.1 | spells | 1 | — | B | `artifacts/epic_8/E8.8_cycle_receipt.md` / `0aa4a3672f` |
| E8.10 | Psionic powers on the spell surfaces (was E8.9) | opus | complete | E8.8, E8.6 | spells | 1 | sheet | B | `artifacts/epic_8/E8.10_cycle_receipt.md` / `c714a1f146`, `0c5261fedf` (14 of 14 psionic classes; census E8.9/E8.10 class rows 14 -> 0; power points are the base ladder summed, psion 20th base 32 -> 343) |
| E8.11 | An archetype's granted casting class prints its spell rows | opus | complete | E8.6 | spells | 1 | — | B | `artifacts/epic_8/E8.11_cycle_receipt.md` / `2d8e6eaef2`, `7e9d1d5a8a` (a held `SpellcastingLevels` rule gives a tabled caster its per-day and spells-known engine rows: Psychic Detective at Investigator 1 and 4, Vigilante Zealot/Warlock/Cabalist; the template's `SpellCell` -10 takes the Investigator's extracts; 15 granting rules counted: 5 covered, 5 owned-class, 5 monster (STC-47); root 8818, desktop 1572 passed, 0 failed; frontend 231/231) |
| E8.12 | The rule package and the corpus sweep follow the item spell lines | opus | complete | E8.5 | spells | 1 | — | B | `artifacts/epic_8/E8.12_cycle_receipt.md` / `afc05d660b` (the 33 were a converter regression, not staleness: E8.5's SPELLS-only `raw_tokens` replaced 20 records' base rows, a fresh conversion lost 12 rules and 4 grants; a shipped list omitting a base-row key now reads the base row; package byte-equal, 0 files under `data/` written; the sweep matches a line with whole PI parts redacted, 17 counted; corpus-sweep 17 -> 0, sheet-rules-check 33 -> 0, `package_on_disk_is_fresh_and_clean` ok; licence audits PASS; desktop slow 276/277, the 1 is E3.18's, fixed in `44697bd0c3`) |
| E8.13 | The Spells tab's first sentence does not deny the per-day numbers under it | opus | todo | E8.4 | spells | no | sheet | B | |
| E8.MC | Merge check for Epic 8 | fable | partial | E8.6, E8.7, E8.8, E8.10, E8.11, E8.12, E8.13 | spells | all | — | B | `artifacts/epic_8/E8.MC_cycle_receipt.md` (r12 attempt 1: the full gate on a fresh guest at `9d7d6822a7` is red in 4 of 51 stages; the slow list is closed here (E8.11's test) and `test_inventory.py check` now fails on an unlisted slow test; the slow tier then ran: 374 of 376, red `package_on_disk_is_fresh_and_clean` (E8.12) and one desktop test (E3.18); the corpus sweep (17) and the rule package check (33) wait on E8.12; G-E8 6 of 6 rows on the surface census (2 stale E2.6 probes moved, gap rows 2 -> 0 of 107; `spell-fields.tsv` keeps 524 named rows); 12 of 12 smoke rows; three printed pages read; discovered E8.13) |
| E7.1 | Final acceptance, retrospective, sweep | fable | todo | E4.MC, E5.MC, E6.MC, E8.MC, C3 | main | all | gate | D | |
| E7.2 | Release notes and the pointer | opus | todo | E7.1 | main | no | — | D | |
| E7.3 | Architecture docs | opus | todo | E7.2 | main | no | — | D | |
| E7.4 | Graphify, last | opus | todo | E7.3 | main | no | — | D | |
| E7.5 | The PR, the merge, the publish | opus | todo | E7.4 | main | no | — | D | |
