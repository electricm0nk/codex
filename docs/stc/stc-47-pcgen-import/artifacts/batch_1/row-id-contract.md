# STC-47 batch 1: the row-id contract

`row-id-contract.tsv` is the one table that emitters (A1, A2, A3, B1, C) and the comparison reader (F) work from
in parallel (`plan.md §3`). Each line is one PCGen key pattern of one mechanism: the engine row id that must hold
its value, the packet that emits that row, the comparison file that reads it, and the value's form.

The table covers the mechanisms of packets A1, A2, A3, B1, C and F whose fix adds a row
(`awk -F'\t' 'NR>1 && $7 ~ /^(A1|A2|A3|B1|C|F)$/' plan-class.tsv`). Key shapes come from the difference table,
with each name and number collapsed:

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
P=docs/stc/stc-47-pcgen-import/artifacts/batch_1/plan-class.tsv
awk -F'\t' 'NR==FNR{if(FNR>1&&$7~/^(A1|A2|A3|C|B1|F)$/)pk[$1]=$7; next} FNR>1&&($5 in pk){k=$2; gsub(/[0-9]+/,"N",k); m[pk[$5]"\t"$5"\t"$6"\t"k"\t"($4=="absent"?"C-absent":"C-has")]++} END{for(x in m)print m[x]"\t"x}' $P $D
```

## Rules every packet follows

- **Existing ids are not renamed.** A line marked EXISTING reuses an id the engine or hub already emits. Only
  its population changes (for example, one row per weapon copy instead of one per record).
- **Id style.** `<domain>.<quantity>.<subject>`, as in `skill.total.<s>`, `defense.total_save.<save>` and
  `combat.weapon_attack_bonus.<slug>`. The subject comes last, so a reader can strip a fixed prefix.
- **Value forms.** `integer` and `signed`: `ExplanationDto.value` (i16). The reader prints it as `number()`
  does, with no `+`. `flag`: value 1 or 0. `text`: value 0, and the detail opens with the printed text and then
  `:`, as `combat.weapon_damage_total.*` does today (`1d8+4: damage with ...`).
- **The copy id (F3, armour lines).** `<copy>` is `normalize_weapon_identity(record key)` for a kind's first
  held copy, and `<copy>.<n>` for the n-th further copy (n = 1, 2, ...). This is the hub's existing `copy_row`
  form (SD-42 E4.15, `push_weapon_damage_total_rows`). Every copy gets its own rows. The rule that a copy shares
  the first copy's row when the totals print the same goes away. **No new engine input:** the engine emits the
  rows per copy ordinal. The hub (A3) writes the copy's saved name (`CopyFacts.name`, else the record's name)
  into the naming row's detail: `with the equipped <name>:` for weapons, `the worn <name>:` for armour and
  shields. The reader keys a line by `weapon_key(<name>)` and its `unique()` `#k`, as it does today. Copies are
  emitted in copy-ordinal order.
- **Q1 (operator, 2026-12-10):** where PCGen departs from the printed rule, the emitted value is Codex's, and the
  difference stays as a ruled row (F8). An id's value is never bent to match PCGen. Where PCGen is right, the
  value matches PCGen.
- **Q2:** a feat that a worn item grants is a `feat.granted.<f>[.<t>]` row whose detail names the item. It is
  never added to the chosen feats.
- **Q3:** the monster and drone files are batch 2. No line here is for them.
- A packet that needs a row this table lacks adds its proposed line to
  `/home/ubuntu/cargo-target/stc47-handoff/batch1/contract-additions-<packet>.tsv`, in this table's columns.

## Mechanisms with no new id

These mechanisms change the value of rows that already exist, or change only the comparison's predicate. They
have no line in the table:

- A1, F6 fold and hand fixes: worn-item-skill-bonus (`skill.total.<s>`), combat-maneuver-totals,
  armour-class-misc-part, armour-class-total-unattributed, antipaladin-charisma-to-saves, class-speed-bonus,
  psionic-body-hit-points, dragon-disciple-ability-boost, base-save-bonus, uncanny-dodge-flat-footed.
- A3: armour-or-load-slows-speed (`speed.land`).
- B1: armour-or-shield-bonus-of-an-item (`defense.armor_class.*`).
- F9: item-spell-not-imported and racial-spell-not-imported. A spell in a granted book is not chosen. The
  change is on PCGen's side of `pcg_import_parity.rs`, and no engine row is involved.
- F8: domain-slot-counted-apart and the five ruled mechanisms. These are ledger rows, not engine rows.

## What this contract does not settle

1. **How the import gate reads granted feats.** `pcg_import_parity.rs` builds its view from `ImportFile` and
   cannot link the desktop crate. The `feat.granted.*` rows come from the root crate (A1: `feat_pillars.rs`,
   `class_shared_core.rs`). Proposal: A1 exposes one `pub` function in the root crate that returns the
   granted feats with their targets and sources. The explanation rows and the import gate both call it. If the
   function cannot be reached without the full compute, F moves the granted-feat comparison to the desktop gate,
   reading the same ids. This must be settled between A1 and F before F writes the arm.
2. **The special-ability pool.** `SheetLineDto` carries `kind` but not the rule's `pool`. F should look up the
   line's rule by id in the sheet-rule package and keep the lines whose pool is `special_ability`. If the package
   cannot be reached from the desktop test, A3 adds a `pool` field to `SheetLineDto`. That is an A3 file, so F
   must ask for it through `needsOtherFiles` and not write it. I did not count how many of the 215 PCGen names
   equal the record's folded label (`plan.md` F5, risk).
3. **PCGen's definitions of some parts.** `initiative.misc` and `initiative.bonus` both read 0 on the one export
   I read. I did not establish which bonus PCGen puts in which. `attack.<melee|ranged>.misc` (values 0 and 1) is
   proposed as total − base attack − ability − size, which is not checked. Save misc as total − base agrees with
   one export (`aegis`: 8 − 4 = 4). A1 checks each part against the oracle's output template before it fixes a
   value.
4. **The words of a weapon's category.** PCGen prints forms like `Simple-Both (Melee)`, `Non-Standard-Melee` and
   `Natural-Natural,Melee`. Whether the engine can produce PCGen's exact words, or the reader should compare
   only the proficiency part and the use part as the import gate does for Pack B, is open for A2 and F.
5. **Per-spell books.** PCGen keys a spell by its book's folded name: `knownspells`, `preparedspells`, `class`,
   a class's name (`inquisitor`, `medium`), `racial`, `magicitem`, or an item's own name. The engine keys a spell
   by its source (`spell_use.<kind>.<source>`). F maps book to source: `racial` is `race`; `magicitem`, or a book
   whose words are a held item's, is `item.<item>`; every other book is the class of `SPELLLISTCLASS.<sc>`
   (the reader holds `sc` in the key). The item case is not checked against the exports. When a book holds an
   at-will use, PCGen may print no `times` value. The table emits none then, and this is not checked either.
6. **Psionic per day.** The 9 `per_day` rows (`awk -F'\t' '$5=="psionic-manifesting-numbers"&&$2~/per_day$/{n++} END{print n}' $D`) of psionic classes hold power points, not slots. Whether C puts
   power points in `total_spells_per_day.spell_level_<n>`, or those rows become a ruled row, is open.
7. **Gear weight per place.** `compute_encumbrance(...).per_item` gives one weight per item. A gear line is
   per item and per place (`gear.<g>@equipped`, `@carried`, a container). F must split an item's weight by the
   quantity at each place, using the per-copy quantities that `codex_view` already reads. Lines with no record
   weigh 0 (`plan.md` F2).
8. **Load words.** Codex's `level` reads `Light`, `Medium`, `Heavy` or `OverHeavyCapacity`. I did not find
   PCGen's word for the last one in the exports.
9. **Damage reduction from two bypasses.** The table gives one row per bypass. I did not see how PCGen prints
   two kinds of DR on one character (all 5 rows hold one: `awk -F'\t' 'NR>1&&$2=="dr"' $D`).
10. **Thrown lines of a copy.** The existing thrown line is `weapon_line_name(key, THROWN_LINE)` for the
    kind's first weapon. A further copy's thrown line is proposed as `<thrown slug>.<n>`. This is not checked
    against `weaponsTabModel.ts` or the print.
11. **Class name folds.** `<class>` in the casting ids must fold to PCGen's class name. Where an archetype or a
    variant class prints under another name, the rows read `absent`. I did not list these cases.

## What the table does not prove

It fixes names, not values. A new row closes a difference only when its value equals PCGen's, or when a ruled
row covers it. The plan's upper bound holds (`plan.md §1`). Up to 206 `skill.misc.<s>` rows (`awk -F'\t' 'NR>1&&$2~/^skill\.[^.]+$/{n++; if($5~/refused/)r++} END{print n-r}' $D`) will still differ
until their totals' causes close.
