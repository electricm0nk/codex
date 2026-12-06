# Drizzt Do'Urden: conversion notes

The 3rd edition printing (Forgotten Realms Campaign Setting, 2001: Fighter 10 / Barbarian 1 / Ranger 5, drow,
chaotic good), converted to Pathfinder 1e by the nearest class and feat of the same name (`decisions.md` D-7).
Facts only; no book or novel text is copied. The row is `named-builds.tsv`'s `drizzt_dourden`; the `.pcg` is
written from it by `scripts/oracle_harness/make_build_characters.py`, and the export and PDF are PCGen's.
One line per choice; a line names what Pathfinder lacks and where it goes instead.

- class fighter: Fighter 10, the same class in the Core Rulebook; listed first, so it takes the first-level hit die.
- class barbarian: Barbarian 1, the same class; the printing's rage is Pathfinder's Rage.
- class ranger: Ranger 5, the same class; the printing's favoured enemy, spells and animal companion are not chosen (no class option is chosen in the set).
- race Drow: Pathfinder's Drow (Advanced Race Guide), not Drow Noble.
- scores STR=13;DEX=18;CON=17;INT=17;WIS=17;CHA=12: the base scores, chosen so PCGen's finished scores equal the printing's (Str 13, Dex 20, Con 15, Int 17, Wis 17, Cha 14) after Pathfinder's drow adjustments (+2 Dex, -2 Con, +2 Cha); the printing's level increases are folded into the base.
- align CG: chaotic good, as printed.
- feat Blind-Fight: the same feat.
- feat Combat Reflexes: the same feat.
- feat Dodge: the same feat.
- feat Improved Initiative: the same feat.
- feat Improved Two-Weapon Fighting: the same feat.
- feat Mobility: the same feat.
- feat Quick Draw: the same feat.
- feat Two-Weapon Fighting: the same feat.
- feat Weapon Focus (Scimitar): the same feat, the same weapon.
- feat Weapon Specialization (Scimitar): the same feat, the same weapon.
- feat Track: not a Pathfinder feat; Pathfinder's ranger has Track as a class feature, so the build lists no feat.
- Armor +4 mithral chainmail: the same armour, Pathfinder's mithral chainmail with a +4 enhancement.
- WieldMain +3 frost scimitar: the printing's main-hand scimitar, Pathfinder's scimitar with +3 and frost.
- WieldOff +2 defending scimitar: the printing's off-hand scimitar, Pathfinder's scimitar with +2 and defending.
- custom Twin Sword Style: a feat Pathfinder has none of by that name; it stays out of the .pcg and E4.12 adds it through the Custom tab.
- custom Figurine of wondrous power (onyx panther): Pathfinder's figurines have no onyx panther; it stays out of the .pcg and E4.12 adds it through the Custom tab.
- hit points: the set's rule (the die's maximum at the first level, then half the die plus one), not the printing's rolled total; PCGen gives 133.
- deity: the printing names Mielikki, a Forgotten Realms deity Pathfinder's data lacks; no deity is chosen (the set chooses none).
- skills: the printing gives totals, not ranks; no skill rank is chosen (the set chooses none).
- name: the `.pcg` carries the folder name, as every character in the set does; E4.12 names the starter character.
