# One rule-data language: the two ways, and the one the rule picks

Two languages hold rule data in this repo. This page puts them side by side, so that the operator can pick one (ruling 7,
question O-11). It applies the rule that `decisions.md` D-32 fixed before the count ran. Nothing is built by this page.

- **Way A, the pack language, grown:** `docs/packs/`, rules 1.2. Rule packs use it today. It has no game word in it.
- **Way B, the sheet-rule language, grown:** `src/rules_core/sheet_rule.rs`. Pathfinder and Starfinder use it today. The
  words of the d20 family (six abilities, three saves, armor class) are built into it.

A **kind** is one thing a rule can say, for example "the character holds record X". Every figure comes from the count page
`language-count.md` beside this one. Its command, which also prints every figure below that names no other command, is
`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --tables`.

## The answer

**The rule picks way A: grow the pack language.** It has 1 `no` over the three samples; way B has 17 (`--tables`, T1).

**The pick is the operator's.** Three options:

1. **The pack language, grown.** The recommendation. First step: move the small book and compare it with today's sheet,
   before anything else is moved.
2. **The sheet-rule language, grown.** Less work for Pathfinder, more for every other game.
3. **Wait.** Do only that first step, then pick.

The one thing that can turn the answer: **is the screen and sheet layout part of the rule language?** See "How firm is it".

## The two ways, side by side

| (figures: `--tables`, T1 to T3) | A: the pack language, grown | B: the sheet-rule language, grown |
|---|---|---|
| Who uses it today | the existing pack repo: 2,143 records (`language-count.md`, "Sample 3") | Pathfinder: 101,468 rules, and Starfinder (not counted) |
| What it says today of the other one | 97 of 210 kinds | 28 of 61 shapes |
| Needs a change | 111 kinds, in 10 changes (G1 to G6, G8 to G11; G12 to G14 come from the third sample) | 13 shapes, in 5 changes (S1 to S5; S6 comes from the third sample) |
| Needs a part that does not exist | 2 kinds, 1 part: a second creature with its own values | 20 shapes, 4 parts: creation screens, printed sheet, PDF form and item slots, all as data |
| Game words in its core | none | the d20 family's; S1 takes them out |
| Pathfinder rules it can hold today | 26,413 of 101,468 (26.0 %) | all |
| Promise to pack makers | written down: a 1.x version only adds (`docs/packs/versions.md`) | none written for packs |
| What must be moved | all Pathfinder rules, by a program; then Starfinder | the existing pack, and every pack a maker has made on rules 1.x |
| What a new game needs | a pack, and no change in Rust if the language says its rules | S1 first; its screens and sheet stay hand-made until the four parts are built |

### What way A adds

In the order that frees the most Pathfinder rules. "Then sayable" is the share of the 101,468 rules, each step added to
the ones before (`--tables`, the step table of sample 1).

| Step | What is added | Then sayable (`--tables`) |
|---|---|---|
| today | | 26.0 % |
| G2 | a record gives or takes away other records and facts | 35.0 % |
| G9 | a computed number on a record's own line or in its words | 44.8 % |
| G3 | levels: total and per class, growth after creation | 52.4 % |
| G8 | requirements; picks with a filter; counts of held records | 61.0 % |
| G1 | conditions joined with and, or, not, at least N; "holds record X" | 82.9 % |
| G4 | bonus types with a stacking rule each | 90.7 % |
| second creature | a companion that reads its master's numbers | 93.9 % |
| G6 | an effect on one carried thing | 96.6 % |
| G5 | an effect on what the player picked, or on a group | 99.1 % |
| G10, G11 | dice by formula; a write-in box of a record | 100.0 % |

G12 (a number or switch set during play), G13 (a note on a number) and G14 (any sign in a name) free no Pathfinder rule.
The third sample asks for them.

**Read this table with care: it is most of a rule engine.** "A 1.x version may add it" says that no pack breaks. It
does not say that the work is small. No change was designed or priced.

### What way B adds

| Change or part | What is added |
|---|---|
| S1 | abilities, saves and games named by data, not by a fixed list in Rust |
| S2 | a value with a current side and a maximum, or a switch, set during play |
| S3 | set, cap and minimum on a whole total |
| S4 | free fields on a record, and formulas that read a field of a worn or picked record |
| S5 | a table as data |
| S6 | either-or pick sets, and picks made again in play |
| creation screens | the steps that build a character, as data |
| printed sheet | where each value stands on the page, as data |
| PDF form | which value fills which field, as data |
| slots | containers with a number of slots |

S1 reaches through the whole language, because the six abilities are a fixed list in it. The parked systems need it too: 8 of the 30
`gaslight` records read by hand would import with no error and be wrong, because class skills, money and stacking are
fixed per game in Rust (`language-count.md`, "30 records of `gaslight`, by hand"). Way A meets the same need with G4 and
the pack's own words.

## The rule, applied

The rule (`decisions.md` D-32): the language that needs fewer `no` rows over all three samples wins. If equal, the one with
no game word in its core.

| Sample (`--tables`, T1) | A: `no` rows | B: `no` rows |
|---|---|---|
| The small Pathfinder book (`qadira_gateway_to_the_east`, 209 rules) | 0 | 0: its rules are in this language |
| The ten parked systems | 0 | 0: the converter writes this language. 22 token types have no converter row and no verdict, for A or B |
| The existing pack repo (14 gap classes, 45 used shapes) | 1 | 17 |
| **Sum** | **1** | **17** |

All Pathfinder books are not one of the three samples. With them A has 2 `no` kinds more, both the same missing part.

## How firm is it

The 17 rows are not 17 separate problems. By part (`awk -F'\t' '$1~/^pack:/ && $7=="no" && $6+0>0{split($8,a,":");n[a[1]]++} END{for(k in n)print k,n[k]}' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule-kinds.tsv`):
printed sheet 8, creation screens 4, PDF form 3, slots 2. So I applied the rule again on narrower readings.

| Reading | A | B | The rule picks |
|---|---|---|---|
| As fixed: rows | 1 | 17 | A |
| Missing parts, not rows | 1 | 4 | A |
| Screens, printed sheet and form left out: rows | 1 | 2 | A |
| The same, by missing parts | 1 | 1 | A, by the tie rule (no game word) |
| Slots left out as well | 1 | 0 | **B** |

**Are screens and the sheet a job of a rule language?** I say yes, because the operator asked for it: *"packs should come to
some degree with their own plan for rending character sheets, both on screen and in physical print"*, and *"could we
implement a system that allows the 'code' to be data formated very specifically so that our code could read it to render and
print?"* (`docs/stc/stc-52-intake.md`, "Under discussion, not ruled"). He called it a talk and not an order, so it is his to confirm.
If he says no, the rule gives a narrow A or, without slots, B.

**What speaks for B, and the rule does not see it.** The rule counts only `no`. It does not weigh the 111 changes of A
against the 13 of B, or that 74.0 % of the Pathfinder rules cannot move on day one (100 less the 26.0 of `--tables`, T3). Counted by work on
Pathfinder alone, B is ahead.

**What speaks for A, and the rule does not see it.** The operator plans to move the existing core into the pack system
(`decisions.md` D-33). Games outside the d20 family are wanted. And makers of packs already hold a written promise, which way B
would break.

## What happens to the Pathfinder rules under a `no`

D-32 asks this for each `no` row that covers more than 5 % of the Pathfinder rules. **No row does.** Both `no` kinds
together cover 3,226 of 101,468 rules, 3.2 % (`--tables`, T3). The two kinds are "my master's level" (`MasterLevel`) and "a
number of my master" (`MasterVar`).

They still need an answer, so here it is.

- **Who they are.** Companions, mostly. 2,422 rule files hold one of the two kinds, and 2,168 of them are in the folders
  `companion_mod` and `companion`:
  `grep -rlE '"Master(Level|Var)"' data/sheet_rules --include='*.json' | awk -F/ '$3!="_vars"{t++; if($4~/^companion/)c++} END{print t,c}'`.
  That counts files; 3,226 counts rules.
- **Nothing is lost at a move.** These rules compute no number for Pathfinder today: the sheet-rule engine has no link from a
  Pathfinder companion to its master, so it prints them as words (`src/rules_core/sheet_rule.rs`, the comment at
  `master_vars`; read, not run). The link exists for the Starfinder drone only. The companion numbers Pathfinder does compute
  come from hand-written Rust (`src/rules_core/pilot_compute/companion.rs`), which neither language holds.
- **Under A:** they move with their words until the second creature is built. 422 of them need nothing but that part
  (`--tables`, "rules it frees alone").
- **The Starfinder drone must not lose its numbers.** It computes with the master link today
  (`src/rules_core/pilot_compute/sf_companion.rs`). So Starfinder cannot move before the second creature is there.
- **Under B:** nothing to do for the language. Pathfinder needs the link in the app in both ways.

The larger question is not the 3.2 %. It is the 74.0 % that wait for a `change` (`--tables`, T3). Until a book's rules are all sayable it
stays in the sheet-rule language, and both engines stay. No rule is moved as words only when it computes today.

## What each pick means for STC-53

| | A | B |
|---|---|---|
| First step | move the small book by a program, compare every value with today's sheet. It needs changes for 163 of its 209 rules: `--tables` (T3) counts 46 that can be said today | S1, then move the existing pack by a program and compare |
| What stops it | the small book cannot be made equal, or the changes it needs turn the pack language into the other one | S1 changes the numbers of a Pathfinder sheet |
| New Pathfinder books meanwhile | go on in the sheet-rule language; the program moves them later | no change |
| One grammar in several parsers | each formula change is made three times: `crates/formula-sheet/src/lib.rs`, `crates/codex-pack/src/lib.rs`, `scripts/tests/test_pack_formula_grammar.py`. Make the first two one before G1 | no such cost |
| When one engine is left | after the last book and Starfinder have moved | after the packs have moved and the four parts exist |

`pack-design.md` (card E6.3) is written for A and marks what changes if the pick is B (`decisions.md` D-33).

## Does not cover

- **Rules that are hand-written in Rust and in no data.** They are in no count here, and can be the larger part: creation,
  levelling, spell slots, attacks, encumbrance. Whichever way is picked, they must become data or stay in a built-in part.
  For size only: `find src/rules_core -name '*.rs' -print0 | xargs -0 cat | wc -l` prints 245,422 lines, tests and data tables
  included; how many of them are rules was not measured.
- **Cost.** No hours are given, because nothing was designed or timed. "10 changes against 5" is a count, not a size.
- **Whether a rule really moves.** No Pathfinder rule was translated. 97 kinds were tried on one invented case each; the
  `change` and `no` verdicts are a reading of the code (`language-count.md`, "Does not cover").
- **Starfinder** and the third built-in system are in no count.
- **Other kinds of games.** One game outside the d20 family was counted. A second could ask for shapes neither language has.
- **The five readings above** are my own. Only the first is the fixed rule.
- **Speed.** No one measured the pack engine on a character with hundreds of records.
