# What each rule language can say: the count

Two languages hold rule data in this repo. The **sheet-rule language** (`src/rules_core/sheet_rule.rs`) carries Pathfinder
and Starfinder. The **pack language** (`docs/packs/`, rules 1.2) carries packs. This page counts what each cannot say. It
does not choose; the decision page does.

The verdicts are in `rule-kinds.tsv`, one row each, written by hand. The counts are made by `rule_kind_count.py`. Unless a
paragraph names another command, every figure below is printed by `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --tables`.

## In short

- **The pack language says 97 of the 210 kinds of the sheet-rule language today.** 111 need a change that a 1.x version may
  make. 2 need a part the engine does not have: a second creature that reads its master's numbers (`--tables`, T1).
- **Counted by rules, it says far less:** 26.0 % of the 101,468 Pathfinder rules, 22.0 % of the 209 rules of the
  small book (`--tables`, T3).
- **The sheet-rule language says 28 of the 61 shapes of the pack language.** 13 need a change. 20 need a part it does not
  have: creation screens, printed sheet, PDF form and slots as data. The third sample uses 17 of those 20
  (`--tables`, T1).
- **By the pick rule** (fewer `no` rows over the three samples, D-32) **the pack language wins**, 1 against 17 on the gap
  classes and shapes of the third sample; neither of the other two samples gives the pack language a `no` (`--tables`, T1).
- The `no` of the pack language covers 3.2 % of the Pathfinder rules, under the 5 % at which the decision page must say
  what happens to them (`--tables`, T3).

**How far to trust that.** The pick rule counts `no` rows only, and the 20 are 4 missing parts against 1. If screens,
printed sheet and PDF form are judged not to be a job of a rule language, 2 `no` shapes remain (`slot_container` and an
item's slot), against 1 missing part on the other side: close to a tie. And `change` is a wide word here: a 1.x version may
add each of the 111, but together they are most of what the sheet-rule language does.

## The verdicts

| Verdict | It means |
|---|---|
| `yes` | the schema accepts it and the engine computes it today, with one field or function made for it |
| `change` | a 1.x version may add it: a kind, an optional field, a screen or sheet piece, a formula function, a higher limit |
| `no` | it needs a part the engine does not have |

Printing is not a `yes`. The column `prints` says what a maker can do until then: `prints` = the words only; `coded` = the
number can be forced today with helper values (a value set to 0 or 1 and read by a condition). 58 of the 111 `change` kinds
are `coded`: `awk -F'\t' '$7=="change" && $9=="coded" && $1!~/^(pack|gap)/' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule-kinds.tsv | wc -l`.
They are not a `yes`, because every rule then needs its own invented values, and those print on the sheet.

## Both directions

| Rows | yes | change | no | sum |
|---|---|---|---|---|
| pack language: all 210 kinds | 97 | 111 | 2 | 210 |
| pack language: kinds all Pathfinder data uses | 88 | 107 | 2 | 197 |
| pack language: kinds the small book uses | 47 | 42 | 0 | 89 |
| pack language: kinds the parked systems reach | 62 | 82 | 0 | 144 |
| pack language: gap classes of the third sample | 0 | 13 | 1 | 14 |
| sheet-rule language: shapes of the pack language | 28 | 13 | 20 | 61 |
| sheet-rule language: shapes the third sample uses | 19 | 9 | 17 | 45 |
| sheet-rule language: gap classes of the third sample | 8 | 6 | 0 | 14 |

Per enum, and per group of shapes (`pack:` = can the sheet-rule language say it; `gap:` = a gap class of the third sample):

| Enum | yes | change | no | sum |
|---|---|---|---|---|
| Ability | 6 | 0 | 0 | 6 |
| Applies | 3 | 7 | 0 | 10 |
| BonusTarget | 25 | 7 | 0 | 32 |
| ClassRef | 0 | 2 | 0 | 2 |
| Cmp | 6 | 0 | 0 | 6 |
| CountsAs | 0 | 3 | 0 | 3 |
| DeityRef | 0 | 2 | 0 | 2 |
| Effect | 0 | 8 | 0 | 8 |
| Expr | 21 | 8 | 2 | 31 |
| Fact | 0 | 10 | 0 | 10 |
| Granter | 0 | 6 | 0 | 6 |
| HeldFilter | 0 | 3 | 0 | 3 |
| Holdable | 0 | 24 | 0 | 24 |
| OptionSet | 11 | 3 | 0 | 14 |
| ProfRef | 0 | 9 | 0 | 9 |
| ProseFamily | 6 | 0 | 0 | 6 |
| ProsePiece | 1 | 4 | 0 | 5 |
| Save | 3 | 0 | 0 | 3 |
| Scope | 2 | 5 | 0 | 7 |
| SheetValue | 3 | 1 | 0 | 4 |
| SpellKind | 5 | 0 | 0 | 5 |
| StackMode | 1 | 2 | 0 | 3 |
| Subject | 1 | 1 | 0 | 2 |
| ValueRole | 0 | 3 | 0 | 3 |
| WeaponRef | 3 | 3 | 0 | 6 |
| gap:pack | 0 | 6 | 0 | 6 |
| gap:sheet | 8 | 6 | 0 | 14 |
| pack:effect | 4 | 3 | 0 | 7 |
| pack:field | 4 | 1 | 1 | 6 |
| pack:form | 0 | 0 | 4 | 4 |
| pack:formula | 14 | 4 | 0 | 18 |
| pack:kind | 2 | 4 | 3 | 9 |
| pack:layout | 0 | 0 | 8 | 8 |
| pack:manifest | 0 | 1 | 0 | 1 |
| pack:piece | 2 | 0 | 4 | 6 |
| pack:stacking | 2 | 0 | 0 | 2 |

## Sample 1: Pathfinder, and the small book

The small book is `qadira_gateway_to_the_east`. A rule is counted as sayable when every kind in it is a `yes`. The stricter
column also asks that the rule has no condition on the record itself and no computed number printed on its own line: the
pack language has neither, and no single kind shows it.

| Rules | rules | every kind yes | and no gate or number of its own | hold a `no` kind |
|---|---|---|---|---|
| `data/sheet_rules/qadira_gateway_to_the_east` | 209 | 54 (25.8 %) | 46 (22.0 %) | 0 (0.0 %) |
| `data/sheet_rules` | 101,468 | 30,902 (30.5 %) | 26,413 (26.0 %) | 3,226 (3.2 %) |

What each change is worth, over all Pathfinder rules. One rule may need several.

| Change | kinds | rules that need it | rules it frees alone | small book: need it |
|---|---|---|---|---|
| G1 | 31 | 28,987 | 1,705 | 65 |
| G2 | 23 | 31,763 | 9,150 | 47 |
| G3 | 10 | 20,506 | 1,320 | 27 |
| G4 | 2 | 9,549 | 3,858 | 51 |
| G5 | 21 | 2,540 | 152 | 25 |
| G6 | 4 | 3,526 | 701 | 3 |
| G8 | 9 | 28,105 | 3,572 | 26 |
| G9 | 7 | 19,629 | 8,012 | 50 |
| G10 | 3 | 705 | 0 | 0 |
| G11 | 1 | 187 | 16 | 2 |
| G12 | 0 | 0 | 0 | 0 |
| G13 | 0 | 0 | 0 | 0 |
| G14 | 0 | 0 | 0 | 0 |
| P-creature | 2 | 3,226 | 422 | 0 |

Added one after the other, the one that frees the most first:

| Step | rules sayable | share |
|---|---|---|
| today | 26,413 | 26.0 % |
| + G2 | 35,563 | 35.0 % |
| + G9 | 45,408 | 44.8 % |
| + G3 | 53,216 | 52.4 % |
| + G8 | 61,871 | 61.0 % |
| + G1 | 84,127 | 82.9 % |
| + G4 | 92,043 | 90.7 % |
| + P-creature | 95,254 | 93.9 % |
| + G6 | 98,059 | 96.6 % |
| + G5 | 100,576 | 99.1 % |
| + G10 | 101,281 | 99.8 % |
| + G11 | 101,468 | 100.0 % |

G12, G13 and G14 free no Pathfinder rule. They come from the third sample.

## Sample 2: the ten parked systems

By script over `data/pcgen-systems`, in tokens. A token type is placed on the kinds that
`data/token_mapping/mapping-table.v1.json` gives it; when it reaches several kinds, the worst verdict counts. "On no sheet
line" is what that table calls metadata.

| System | token types | tokens | on no sheet line | every kind yes | needs a change | no | no converter row |
|---|---|---|---|---|---|---|---|
| 35e | 238 | 209,663 | 105,878 | 38,315 | 63,598 | 0 | 1,872 |
| 3e | 225 | 136,481 | 69,586 | 27,198 | 37,716 | 0 | 1,981 |
| 5e | 97 | 17,562 | 10,806 | 2,311 | 4,445 | 0 | 0 |
| darwins_world_2 | 105 | 8,944 | 5,114 | 938 | 2,749 | 0 | 143 |
| deadlands | 117 | 17,508 | 6,231 | 6,140 | 4,990 | 0 | 147 |
| gaslight | 133 | 11,375 | 5,964 | 2,090 | 3,244 | 0 | 77 |
| modern | 170 | 91,439 | 49,404 | 19,156 | 21,998 | 0 | 881 |
| sagaborn_rpg | 70 | 3,494 | 1,319 | 1,006 | 1,169 | 0 | 0 |
| sidewinder | 53 | 3,921 | 2,968 | 467 | 485 | 0 | 1 |
| spycraft | 91 | 9,846 | 6,980 | 861 | 1,995 | 0 | 10 |

**No token type of the ten systems gives a `no`.** 22 token types have no converter row in any system; the last line of
`--tables` lists `--tables` lists them. They are gaps of the converter and were not judged.

### 30 records of `gaslight`, by hand

A script sees that a token has a converter row. It does not see that the row means the same in this game. I read 30 records
against the game mode at the PCGen pin 7f818006e371188e5717fd18d74d18a420747fc6 (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --gaslight` prints the 30, seed 52).

| Result | Records | Which |
|---|---|---|
| the meaning holds | 22 | the other records |
| a class skill is not worth +3 | 5 | the two Knowledge records, Acrobatics, Perform (Sing), Craft (Structural) |
| the price is a wealth number, not gold | 2 | a rifle and a hat |
| a `Racial` bonus does not stack with another | 1 | Badger |

So 8 of 30 would import with no error and be wrong. The sources, all in `$PCGEN_REPO_DIR`:
`grep -rn 'BONUSSTACKS' system/gameModes/Gaslight system/gameModes/Pathfinder` (the word `Racial` is only in the second);
`grep -rn 'TYPE=ClassSkill' data/gaslight` prints nothing, and Pathfinder's skills carry it;
`grep -rn 'CURRENCYUNITABBREV' system/gameModes/Gaslight`. In this repo the +3 is `TRAINED_CLASS_SKILL_BONUS`
(`src/rules_core/skill_allocation.rs`) and the stacking types are `stacking_types` (`src/rules_core/sheet_rule.rs`): in Rust,
per game. That is change S1. Two more rules differ and touch none of the 30: the table of weapon size steps and the number
of attacks from a high attack bonus.

## Sample 3: the existing pack repo

It is private: counts and function words only. At commit c74398f it holds 2,143 records on rules 1.1
(`awk -F'\t' '$1=="pack:kind"{n+=$6} END{print n}' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule-kinds.tsv`); 1,077 are text
only, and 291 effects are on them (the `third_sample` column of the `pack:` rows; `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --check` walks it again). Its own gap
list has 14 classes. It was written against rules 1.0, and I judged each class again on rules 1.2: all 14 still stand for the pack
language, 13 as a `change` and 1 as a `no`. The sheet-rule language says 8 of the 14, and the other 6 need a change.

A kind that covers a class names it in the column `third_sample`. The 6 classes that no kind covers have a `gap:pack` row
(`awk -F'\t' '$1=="gap:pack"'` on the same file).

## The changes

The number in front of a `change` in `rule-kinds.tsv`. G = to the pack language, S = to the sheet-rule language.

| Change | What is added |
|---|---|
| G1 | conditions joined with and / or / not / at least N; "holds record X"; a condition in words that prints |
| G2 | a record gives or takes away other records and facts, and their effects count |
| G3 | levels: total and per class, points spent per level, growth and new picks after creation |
| G4 | bonus types with a stacking rule per type |
| G5 | an effect on the thing the player picked, or on a group of values |
| G6 | an effect or a condition on a field of one carried thing |
| G8 | a requirement on a record; picks with a filter; a pick count that is a formula; counts of held records; either-or pick sets |
| G9 | a computed number on a record's own line or inside its words; the name of a pick in words |
| G10 | dice whose count is a formula, and steps of die size |
| G11 | a write-in box that belongs to one record |
| G12 | a number or a switch the player sets during play |
| G13 | a printed note on a number |
| G14 | names with any letter or sign inside a formula |
| S1 | abilities, saves and games named by data, not by a fixed list in Rust |
| S2 | a value with a current side and a maximum, or a switch, set during play |
| S3 | set, cap and minimum on a whole total |
| S4 | fields of a free record, and a formula that reads a field of a worn or picked record |
| S5 | a table as data |
| S6 | either-or pick sets, and picks made again in play |

| Missing part | Missing in the language | What it is |
|---|---|---|
| P-creature | pack | a second creature with its own values |
| P-steps | sheet rule | creation screens as data |
| P-layout | sheet rule | the printed sheet as data |
| P-form | sheet rule | a filled PDF form as data |
| P-slots | sheet rule | containers with a number of slots |

## Tried, not only read

`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --examples <new folder>` writes one small invented pack for each `yes` kind (97), and 13 packs that try what a maker
would write for a `change`.

- **The 10 picked with seed 52** (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --pick`): `Ability.Wis` `Applies.Always` `BonusTarget.BaseAttack` `BonusTarget.Skill` `Cmp.Eq` `Expr.SizeMod` `Expr.Var` `OptionSet.Schools` `OptionSet.Skills` `StackMode.Stack`. `codex-pack-check` accepts all 10.
- It accepts all 97, and the engine gives the expected number in every one that has a number.
- **Refused by the checker, as the verdict says:** two conditions joined with `and`; a bonus type on an effect; the thing
  picked as a target; one weapon as a target; a formula as a pick count; `(Grit)d6`.
- **Accepted, and the engine does nothing with it:** a record that gives a record; a record's own `choices`; a build step's own
  `effects` (CODEX-555); a `{value}` inside the words.
- **Accepted, and the number is lost:** an effect that asks for a field of an optional pick. With no pick made, the engine
  drops the whole value and reports an error.
- **Coded with helper values, and right:** "holds record X", "does not hold X", and two conditions as `min(A - 3, B - 2) >= 0`.

The checker is built with `scripts/run_tests.sh -- cargo build --locked -p codex-pack --bin codex-pack-check`. The engine
was run on each `engine.json` by this program, a crate of its own outside the repo (edition 2024) with the dependencies `formula-sheet` (by
path) and `serde_json`:

```rust
fn main() {
    for f in std::env::args().skip(1) {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
        let who = serde_json::from_value(v["character"].clone()).unwrap();
        let sheet = formula_sheet::pack_rows(v["records"].as_array().unwrap(), &who);
        let got = |id: &str| sheet.rows.iter().find(|r| r.id == id).map(|r| r.value.clone());
        let want = v["want"].as_object().unwrap();
        let ok = sheet.errors.is_empty() && want.iter().all(|(k, w)| got(k).as_deref() == w.as_str());
        println!("{} {f} want {} rows {:?} errors {:?}", if ok { "OK" } else { "BAD" }, v["want"], sheet.rows.iter().map(|r| format!("{}={}", r.id, r.value)).collect::<Vec<_>>(), sheet.errors);
    }
}
```

## Does not cover

- **Whether a verdict is right.** `--check` proves that the place a `yes` names exists, not that it does the job. That was
  tried for the 97 `yes` kinds, each on one invented case. The 111 `change` rows, the 2 `no` rows and all rows of the other
  direction are my reading of the code; 13 packs tried some of the changes.
- **Whether a rule can be moved.** A rule whose kinds are all `yes` has not been converted. Nothing was translated.
- **The size of a change.** No change was designed, built or priced. "1.x may add it" is read from the version promise.
- **Starfinder.** Only `data/sheet_rules` was walked. Starfinder data of this repo is in no count here.
- **Hand-written rules.** Character rules that live only in Rust (creation, levelling, spell slots) are in neither count.
- **The use counts** count a kind each time it stands in a rule. A kind used often is not a kind that is hard to add.
- **The parked systems** are counted by token type. Only 30 records of one of the ten were read, so the share of records
  that import with a wrong meaning is known for no system: 8 of 30 is a sample, and nine systems have none.
- **The 22 token types with no converter row** have no verdict.
- **Packs other than the third sample.** A pack of another kind of game may ask for shapes that neither list holds.
- **The third sample on another host.** Without it `--check` says so, and does not compare its counts and classes.
