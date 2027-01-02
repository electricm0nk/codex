> **Package copy (STC-52, cycle 0).** This is the read-only scout's record `language-count-and-run-record`, copied at package build on 2027-01-01.
> Its scripts are in `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/`. Every figure here is the scout's claim; `decisions.md` and `epic-breakdown.md` hold the figures the
> package author ran again. The name of another publisher's game is replaced by "the third built-in system", and its short folder word by
> `<t3>`; put the real folder word back before you run a command that holds `<t3>`. `<the tranche-52 worktree>` is the root of the
> worktree the scout read. In the copied skill diff one publisher name in a context line is replaced by `<a third-party publisher>`, so that hunk
> does not apply as it stands; card E6.5 makes the diff again. The scout's proposed card names (A, B, C, S1, T1 ...) are not the package's card ids; see `card-plan.json`.

# Scout facts: the language count (ruling 7) and the run record (ruling 10)

Read on 2027-01-01 in the worktree `tranche-52` at commit `6e652fbbff3` (`git log -1 --format=%h`). Every command runs from
the root of that worktree. `$S` is the folder of this file. Nothing was built. One small Python unit test was run (named
in item B). No file in the repo was changed.

Words used here. **Sheet rule**: one Pathfinder rule as data (`data/sheet_rules`). **Kind**: one named form that a rule
can take in that language, for example "the character holds record X" or "the larger of two numbers".
**Pack language**: what a `.codexpack` can say (records, formulas, effects, build steps). **Token**: one field of a PCGen
source line.

---

# ITEM A. Count first, then pick the one rule-data language (ruling 7)

## A1. What the code does today

**The sheet-rule language.** `src/rules_core/sheet_rule.rs`. The record is `SheetRule` (line 58). Its parts are enums:
`SheetValue` 127, `Expr` 187, `BonusTarget` 370, `Applies` 444, `Holdable` 472, `Granter` 549, `OptionSet` 569,
`Effect` 588, `Fact` 617. A published schema is made from the same types: `schemas/rules/sheet_rule.schema.json`, held in step by
the test `published_schemas_match_the_serde_types` and the `verify.sh` stage `rules-schema-check`. So the list of kinds
can be read from the schema. No Rust build is needed.

| Figure | Value | Command |
|---|---|---|
| Enums in the schema; kinds (enum members); fields of one rule | 25; 210; 19 | `python3 $S/kinds.py schema \| tail -1` |
| Rule files; rules in `data/sheet_rules` | 70,101; 101,468 | `python3 $S/kinds.py use data/sheet_rules \| head -1` |
| Kinds that the data uses | 197 of 210 | the same command, line 2 |
| Variable tables (not in the two rows above) | 7,734 | `git ls-files data/sheet_rules/_vars \| wc -l` |

Second check of the rule count: the converter's own report says `rules_written` 101468
(`python3 -c "import json;print(json.load(open('data/sheet_rules/_report.json'))['rules_written'])"`).
13 kinds are never used by Pathfinder data (the `=0` entries of the same command): `Cmb`, `Cmd`, `Eac`, `Kac`, `Stamina`, `Resolve`,
`FactRevoke`, `SpellLevel`, `SkillTotal`, `KeyAbilityMod`, `Granter::Race`, `HeldFilter::Any`, `SpellKind::Starfinder`.

**The pack language.** `crates/formula-sheet/src/lib.rs` and `rows.rs`, `crates/codex-pack/src/lib.rs`, rules version 1.2
(`RULES_VERSION`; `docs/packs/versions.md`).

- Formula: 6 node kinds (number, name, die, minus, `+ - * /`, call) (`enum Expr`, `lib.rs` 167 to 176) and 5 functions
  (`ceil floor round min max`, `lib.rs` 158). One comparison, only in an effect's `when`.
- Effect: `target`, `op` (`add` or `set`), `value`, `when`, `cap`, `minimum` (`docs/packs/schema/record.schema.json`).
- Stacking: one switch per value, `sum` or `highest` (`lib.rs`, `enum Stacking`). No bonus types.
- 8 record kinds with a schema (`ls docs/packs/schema/kinds | wc -l`) and 6 screen pieces (`docs/packs/build-steps.md`,
  the table "The screen pieces").
- The engine takes effects only from records the player picked at a build step (`rows.rs`, `pack_rows`, the loop over
  `picked.values()`).

**The big difference.** The sheet-rule language has the d20 family built in: `Ability` is a fixed list of 6, `Save` a
fixed list of 3, `BonusTarget` names armor class, attack and so on. The pack language has no game word in it: each name comes from
the pack. Free holes exist in the first one (`Var`, `BonusTarget::Other`, `Fact` by name), but a game with other
abilities cannot name them in `Expr::AbilityMod`.

**What each sample looks like today.**

| Sample | State of its rules | What the count reads |
|---|---|---|
| Small Pathfinder book | converted to sheet rules | the rules, by kind |
| Parked system (`data/pcgen-systems/`) | raw PCGen tokens only (`data.raw_tokens`); never converted | the token types |
| The existing pack repo | already in the pack language; a list of what did not fit exists | that list, checked again |

So the three samples do **not** give the same unit. One table needs a bridge. The bridge exists for the second sample:
`data/token_mapping/mapping-table.v1.json` (279 rows:
`python3 -c "import json;print(len(json.load(open('data/token_mapping/mapping-table.v1.json'))['rows']))"`) says for each token type
what sheet-rule form it becomes (`maps_to`). The code reads it in `crates/codex-ingest/src/pcgen_import/sheet_rule/table.rs`
(`row_for_head`, line 333).

**Where the third sample is on this host.** A checkout beside the main checkout. Find it without its name: it is the
one that has both `src/MANIFEST.json` and `rules-1.0-map.json`:
`ls -d "$(git rev-parse --path-format=absolute --git-common-dir)"/../../*/rules-1.0-map.json`. It also holds a built
`.codexpack` in its `dist/`. Its contents are **private**: counts and function words only may enter this repo, no record name.
In this repo it is already called "Pack A" (`docs/architecture/rule-packs.md`; `PACK_A_REPO` in
`.github/workflows/pack-a-tests.yml`). A cloud session does not have it, so this part of the count runs on the host. The
public example pack (`docs/packs/example/`) is a fixture, not a real game; it cannot stand in for the sample.

## A2. First numbers

**Small Pathfinder book: `qadira_gateway_to_the_east`.** 209 rules, 84 files, 89 of the 210 kinds used, and 13 record folders
(class, feat, race trait, monster, equipment and more)
(`python3 $S/kinds.py use data/sheet_rules/qadira_gateway_to_the_east | head -2`; `ls data/sheet_rules/qadira_gateway_to_the_east | wc -l`).
It has the widest spread of record folders among the books I ranked that are this small. `kobolds_of_golarion` uses 88 kinds in 173 rules but
has 8 folders and no class.

**Draft verdict, my reading, not proven.** I gave a verdict to 108 of the 210 kinds: the 8 enums that carry logic. "Yes" =
the pack language says it today. The other 102 kinds are mostly nouns (weapon groups, save names); they have no verdict yet.

| Enum | Yes today | of | Not yes |
|---|---|---|---|
| `Expr` | 22 | 31 | `Level ClassLevel CasterLevel SpellLevel HighestSpellLevel HeldCount Choice MasterLevel MasterVar` |
| `Applies` | 3 | 10 | `All AtLeast Not Holds Chosen ItemHas Situational` |
| `BonusTarget` | 22 | 32 | `SkillSituation Damage DamageSize WeaponAttack SpellDc CasterLevel SpellcastingLevels SkillGroup Chosen ChosenSkillRanks` |
| `Effect` | 0 | 8 | all: a pack record cannot give the character another record or a fact |
| `SheetValue` | 3 | 4 | `DiceBySize` (and `Dice` when it holds `size_steps`) |
| `StackMode` | 1 | 3 | `Plain Replace`: no bonus types |
| `Granter` | 1 | 6 | all but `Choice` |
| `OptionSet` | 11 | 14 | `Rules Number FreeText` (free text works as a build-step box, not on a record) |
| **Sum** | **63** | **108** | 45 |

Command: `python3 $S/cover.py data/sheet_rules/qadira_gateway_to_the_east | head -1` (the verdicts are in that script, `YES`).

**Rules whose every judged kind is "yes" today:** 86 of 209 (41.1 %) in the small book; 53 of 173 (30.6 %) in
`kobolds_of_golarion`; 37,553 of 101,468 (37.0 %) in all of `data/sheet_rules` (`python3 $S/cover.py <dir>`, line "all kinds yes").
These shares are too high if anything: a kind with no verdict counts as no obstacle, and the 7,734 variable tables are not read.

**What blocks most, over all Pathfinder rules** (a rule can count in more than one row; same command, `data/sheet_rules`):
given by another rule 22,634; "holds X" 22,186; all-of 15,799; class level 13,215; at-least-N-of 11,624; not 9,386;
typed bonus 9,281.

**The 45 gaps are about 8 changes, not 45** (my grouping, an estimate):

| # | One change to the pack language | Gaps it closes | Seen in the existing pack repo too (its class id) |
|---|---|---|---|
| G1 | conditions joined with and / or / not / at least N; "holds record X"; a condition in words that prints | `Applies.*` | yes, A-5 (words) |
| G2 | a record gives other records or facts; effects count from them | `Granter.*`, `Effect.*` | yes, A-15 |
| G3 | levels: total level and level per class, growth after creation | the level kinds | partly, A-10 |
| G4 | bonus types with a stacking rule | `StackMode.*` | not seen |
| G5 | an effect on "the thing the player picked" or on a group of values | `Chosen`, `ChosenSkillRanks`, `SkillGroup` | yes, A-4 |
| G6 | an effect on a field of one carried thing (a weapon's damage) | `Damage`, `WeaponAttack`, `DamageSize` | yes, A-1 |
| G7 | a second creature with its own values | `MasterLevel`, `MasterVar` | yes, A-2 |
| G8 | picks with a filter; a pick count that is a formula; counts of held records | `OptionSet.Rules`, `HeldCount` | yes, A-9 |

So at least 6 of these 8 gaps hit both a d20 game and a game that is not of that family (the "yes" rows). That is the strongest first sign for the
lead's pick (grow the pack language). It is a sign, not the count.

**Parked systems.** All ten can be measured at the cost of one (the script took under a minute), which answers the operator's worry about a
small sample. Together they use 252 token types; 30 are in all ten, 20 in one only
(last line of `python3 $S/heads.py data/pcgen-systems/*`).
Per system (`python3 $S/heads.py data/pcgen-systems/*`):

| System | Records | Token types | Types with no converter row (ASPECT left out) |
|---|---|---|---|
| 35e | 28,948 | 238 | 15 |
| 3e | 19,266 | 225 | 18 |
| modern | 12,104 | 170 | 9 |
| gaslight | 1,907 | 133 | 5 |
| deadlands | 1,713 | 117 | 7 |
| darwins_world_2 | 1,336 | 105 | 5 |
| 5e | 3,347 | 97 | 0 |
| spycraft | 1,640 | 91 | 3 |
| sagaborn_rpg | 543 | 70 | 0 |
| sidewinder | 919 | 53 | 1 |

The script prints one more for the systems that use `ASPECT`; the converter places every `ASPECT` by a rule of its own
(`aspect_row`, `table.rs` 426), so it is not a gap.
**Warning.** "The converter has a row" does not prove "alike". PCGen has one token set for every game, and what a
token *means* sits partly in PCGen's game mode files (`system/gameModes/` under `$PCGEN_REPO_DIR`), which are not in
`data/pcgen-systems`. Likeness of tokens is therefore an upper limit.
Sample to read by hand: **`gaslight`** (one book, the most token types of the one-book systems, 133; 15 record folders).

**The existing pack repo.** 2,143 records: 1,077 are text only; 291 effects; 64 records with a formula
(`python3 -c "import json,glob;R=[r for p in glob.glob('src/*.json') for r in [json.load(open(p))] if isinstance(r,list)];A=[x for r in R for x in r];print(len(A),sum(bool(x.get('text_only')) for x in A),sum(len(x.get('effects',[])) for x in A),sum('formula' in x or 'by_choice' in x for x in A))"`,
run inside that checkout). It already holds a list of what its rules could not say: `not-in-rules-1.md`, section A, 14
classes A-1 to A-15 with no A-12 (`find . -name not-in-rules-1.md | head -1 | xargs grep -c '^| A-'`). The list was made for its app intake, by function only, with no game name. It was
read against rules 1.0. Versions 1.1 and 1.2 added only form printing (`docs/packs/versions.md`), so the classes should still stand; the
card checks this. **This saves most of the work of the third sample.**

## A3. Cause

Not a defect. Two languages were built for two needs. Why it must be settled now: every screen and print path that shows both
needs two engines (intake rows 5.1 to 5.3).

## A4. Every place the work must reach

The count changes no code. It reads: the schema, `data/sheet_rules`, the mapping table, `data/pcgen-systems`,
`docs/packs/`, `crates/formula-sheet`, and the third sample. It feeds: the split plan (rulings 1, 4, 6) and the STC-53
package. If the pick is "grow the pack language", the later code reach is: `docs/packs/schema/*.json`, `docs/packs/formulas.md`,
`crates/formula-sheet`, `crates/codex-pack` (`parse_formula` is a second parser of the same grammar),
`scripts/tests/test_pack_formula_grammar.py` (a third), `apps/desktop/src-tauri/src/packs/character.rs`, and the
pack screens. Three parsers of one grammar is a cost to name in the decision.

## A5. Proposed work cards

### Card A-1: count what the pack language cannot say, on three samples

- **Counted.** One row per kind of the sheet-rule language (210, from the schema) plus one row per gap class of the
  existing pack repo that no kind covers. Also the **other direction**: one row per shape of the pack language (formula
  nodes, functions, effect fields, record kinds, screen pieces, form and layout pieces), with "can the sheet-rule language say it".
  Without that half the count can only favour one answer.
- **Verdicts.** `yes` = the schema accepts it and the engine computes it today; the cell names the field or function.
  `change` = a 1.x version could add it (add only, `docs/packs/versions.md`); the cell names the change G1 to G8 or a new one.
  `no` = it needs a new major version or a part the pack engine does not have (my draft: `MasterLevel`, `MasterVar`, a second creature).
  A kind that a pack can only print as text is **not** `yes`; it is `change` or `no` with the mark `prints`.
- **Output, two files** under the package's `artifacts/`: `rule-kinds.tsv`, and `language-count.md` with the summary. Columns:
  `enum | kind | uses all Pathfinder | uses small book | token types of parked systems that map here | third sample class | verdict | how or which change | prints`.
  Summary tables: verdicts per sample; rules fully sayable per book; the list of changes with the number of rules each one
  frees, alone and together; the other direction.
- **Parked sample.** All ten systems by script; `gaslight` read by hand: 30 records picked at random with a fixed seed, each read against its
  PCGen line and its game mode file, to see if the mapped meaning is right.
- **Done when.** `python3 <artifacts>/rule_kind_count.py --check` exits 0: every kind in the schema has exactly one verdict
  row, every `yes` names a place in the pack schema or engine, every `change` names a change in the list, and the use counts in the file equal a
  fresh walk. A `--selftest` shows that it fails when one row is deleted. And: 10 `yes` rows picked at random each have a small
  example formula or record that `codex-pack-check` accepts (that build is the card's only build).
- **Files it owns.** New files under `docs/stc/stc-52-<slug>/artifacts/<epic>/`. Start from `$S/kinds.py`, `$S/heads.py` and
  `$S/cover.py` (also in the appendix). A one-time count: it stays in `artifacts/`, not in `scripts/`. Package folders already hold such scripts
  (`git ls-files docs/stc | grep -c '\.py$'` prints 341).
- **Tests that read those files.** None. `python3 scripts/affected_tests.py` finds no rule for a script under `docs/stc` and widens to
  `python3 -m unittest scripts/tests/test_*.py`; those do not read it. Run the script's own `--check` and say so in the receipt.
- **Must not touch.** `src/rules_core/sheet_rule.rs`, `docs/packs/`, `crates/`, any data folder, the other repo. No name from the third sample.
- **Size: medium.** The walk exists; 210 verdicts and the other direction need careful reading. The lead's estimate of one day stands (estimate).
- **Together with others: yes.** It writes only new files. It needs the host for the third sample.

### Card A-2: the decision page

- **Done when.** One page in the package (`artifacts/<epic>/one-language.md`) states the pick, and `decisions.md` holds it with the count as
  its reason. The page shows the two ways side by side: the pack language plus its changes, and the sheet-rule language plus its changes
  (a free list of abilities and saves, tracks, slot containers, build steps, form and layout, a split of the d20 words).
- **Decision rule, fixed before the count runs:** pick the language that needs fewer `no` rows over all three samples; if equal, the one
  with no game word in its core. If the winner still has a `no` that covers more than 5 % of Pathfinder rules, the page says what
  happens to those rules. The 5 % is my proposal, not a measured limit.
- **Files it owns.** That page and one entry of `decisions.md`. `decisions.md` is shared: one writer at a time. **Size: small.** After A-1. It feeds the split plan.

## A6. Open questions for the operator

1. Who makes the pick when the count is in? (a) the lead, by the fixed rule, and you can overturn it; (b) you, from the
   page; (c) the lead now, count only as a check. **My pick: (b)**: ruling 7 says the pick is made with the list, not by whom.

## A7. Does not cover

- The draft verdicts come from reading. No pack was written to prove one. 102 kinds have no verdict.
- Hand-written Rust beside the sheet rules (spell slots, encumbrance, attacks) is a rule in no data. This count does not see it. It can
  be larger than what the data holds. The split plan must size it apart.
- The variable tables (`data/sheet_rules/_vars`), `data/rules_tables` and `data/class_feature_grants` are not walked.
- Starfinder data and the third built-in system are not in the samples of ruling 7.
- PCGen game mode files were not opened. The third sample's gap classes were not checked again one by one.
- Speed of the pack engine on Pathfinder-sized data was not looked at.

---

# ITEM B. The run record (ruling 10)

## B1. What exists today

- **The notes.** I read STC-51, STC-50 and STC-45. All have "User-Visible Changes", in free words with card ids, file paths and
  commands. STC-45 and STC-51 mix Pathfinder and Starfinder lines in one list. No line says which build first held it.
- **A validator is already in place**: `scripts/tranche/validate-tranche-notes.py`. `REQUIRED_SECTIONS` (line 31) holds seven
  headings. Extra headings are allowed. Its test has 9 cases and passes (`python3 scripts/tranche/tests/test_validate_tranche_notes.py`, run).
- **It already runs in two gates**, on the one file that `docs/stc/current-release.json` names: the pull request check
  `.github/workflows/check-release-manifest.yml` line 58 (path filter includes `**/release-notes.md`), and the build
  `.github/workflows/publish-tester-release.yml` line 360.
- **Three more lists of the seven headings**: `tools/release/check_release_manifest.py` 37, `scripts/release/check_promotion_evidence.py` 77,
  `scripts/release/_lib-gates.sh` 17. They check for the seven only. A new heading does not break them, and it is not added to them.
- **The validator's own test runs in no workflow.** `release-tooling-tests.yml` runs `pytest tools/release` only. (This is part of CODEX-178, intake row 5.13.)
- **Old notes.** Of the package notes, the validator refuses nine, STC-27 to STC-35
  (`for f in docs/stc/*/release-notes.md; do python3 scripts/tranche/validate-tranche-notes.py --release-notes-path $f >/dev/null 2>&1 || echo $f; done`).
  No gate reads them, so they stay.
- **The reader.** The public site's agent made its last "What's new" list by hand from six release notes and looked up each build in
  the release list, by its own record in that repo's feature list. Its columns were: version and date, what is new in player words, how checked.
- **The skills.** Edit them in `~/.claude/skills/`. A homelab repo holds a daily copy and says never to edit the copy.

**A timing fact the format must hold.** The build number does not exist when the notes are checked. STC-51 merged as
`338a7284` and only then became `alpha-v0.51.209-338a7284` (`gh pr view 471 --json mergeCommit`, `gh release list --limit 60 | grep 0.51.`).
STC-50 merged in three parts, builds 201, 202 and 203. So "since which build" must accept both an exact build and "the first build of this line".

**A wrong step in the template.** `workflow-instruction-template.md` §11 puts the merge request at step 4 and the release notes at step 5.
In this repo the check before the merge reads the notes, so they must come first. The change below says so.

## B2. Cause

The notes have one list for two readers (the person who checks proof, and the player), and the checker looks only for a heading with any text
under it.

## B3. The proposal

**A fenced block inside `release-notes.md`, not a sidecar file.** Why: ruling 10 says one file per package with the part in it; the gate, the
build and the pointer already go to this file; a second file can be forgotten or drift. A reader needs one line of `awk` to lift the block.

```json player-changes
[
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Every feat prints its rules text."}
]
```

(In the notes this block stands under `## What changed for a player`, between "Summary" and "User-Visible Changes".)

| Key | Rule the checker holds |
|---|---|
| `system` | `pathfinder-1e`, `starfinder-1e`, `<third-system-id>` (ids in `src/rules_core/game_system.rs` 57 to 59), `rule-packs`, `all` |
| `since` | `0.<package number>` = the first build of that line; or `0.<package number>.<build>`. The number must match `bundle_id` in the file, so a block copied from the last package fails |
| `text` | one line, 1 to 300 characters, no card, package or decision id, no repo path, no code mark |

Exactly these three keys: the three things of ruling 10. An empty list `[]` says "nothing changed for a player"; leaving the section out fails.
Left out on purpose: a kind field (new / fixed), links, pictures, a list over all packages (ruling 10: later, with no loss).

**The checker: extend the validator that is there, no new script.** About 50 lines (estimate). It then runs in both gates with no gate work. It adds
`player_changes: <count>` to the report line. **Tried on copies outside the repo**: the
validator's suite grows from 9 to 13 cases and passes; the STC-51 notes with the block pass with `player_changes: 13`; the STC-51 notes
without it fail (commands: in `$S/p/b`, `python3 scripts/tranche/tests/test_validate_tranche_notes.py` and
`python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-51-ui-testing-fixes/release-notes.md`; then the same with `../a/docs/...`).

**Order matters.** `current-release.json` points at STC-51 until STC-52 closes. The checker and the STC-51 back-fill must land in one pull request, or
the check goes red. Changing the STC-51 notes does not harm builds already out: each build's link to its notes is pinned to its own commit
(`publish-tester-release.yml` 465 to 468).

## B4. Every place the change must reach

`scripts/tranche/validate-tranche-notes.py`; its test; `release-tooling-tests.yml` (so the test runs in a gate);
`docs/stc/stc-51-ui-testing-fixes/release-notes.md`; `docs/architecture/release-pipeline.md` (lines 232, 233, 265, 279);
`docs/architecture/testing.md` (line 211: "9 test methods"); the purpose cell of the test's row in `docs/testing/test-inventory.tsv` and the rendered
`.md`; the STC-52 package's closure card; the three skill files (outside the repo). Not reached: the three other heading lists,
the release JSON schemas, the app.

## B5. Proposed work cards

### Card B-1: the checker, its gate, and STC-51 as the first example

- **Done when.** (1) The validator exits 0 on the STC-51 notes and non-zero on the same file with the block removed. (2) Its suite passes with the
  4 new cases, and they failed before the change. (3) `release-tooling-tests.yml` names `scripts/tranche/tests`. (4) On the pull request, both checks are green.
- **Files it owns.** The repo files of B4, except the package's closure card. The full diff for the first four is in the appendix.
- **Tests that read them** (`python3 scripts/affected_tests.py` with the eight file names prints): `python3 -m unittest
  scripts/tests/test_affected_tests.py scripts/tests/test_fast_linker.py scripts/tests/test_pr_tests_workflow.py
  scripts/tests/test_test_inventory.py scripts/tranche/tests/test_validate_tranche_notes.py tools/release/test_write_release_manifest.py`.
  Then `python3 scripts/test_inventory.py check`. No Rust, no screen test.
- **Must not touch.** The three other heading lists; the closed STC-51 package beyond its notes; `current-release.json`.
- **Size: small.** The code is written and tried.
- **Together with others: yes**, except cards that edit `test-inventory.tsv` / `.md`, `docs/architecture/testing.md`, or `release-tooling-tests.yml`
  (a card for CODEX-178 would: give both to one owner).

### Card B-2: the template and the skills

- **Needs the operator's permission first** (outside this repo). **Done when.** The three skill files hold the text of the appendix diff
  (`grep -c 'What changed for a player'` prints 1 or more on the two `SKILL.md` files; `grep -c 'merge request of step 4, so write them'` prints 1 on the template) and the validator path named in the overlay exists in `develop`.
- **Files it owns.** `~/.claude/skills/stc-bundle-authoring/SKILL.md`, its `templates/workflow-instruction-template.md`,
  `~/.claude/skills/stc-codex-overlay/SKILL.md`. Not the homelab copy. Tests: none. **Size: small.** After B-1 is in `develop`. The skill
  folder is not a git repo (`ls -d ~/.claude/.git` fails), so save the three old files first. `release-package-template.md` needs no change.

### Closure line for STC-52's own closure card

"Write `## What changed for a player`; run the validator; put its last line in the receipt." STC-52's own notes are the second example.

## B6. Open questions for the operator

1. May the package change the three skill files? (a) yes, exactly the diff shown; (b) yes, but you read it first; (c) no, keep the rule only in this
   repo. **My pick: (a).** With (c) the gate still holds the rule, because the checker is in the repo.
2. Back-fill only STC-51, or also STC-50, the 128 books? (a) STC-51 only; (b) both. **My pick: (a)**, as the task asks. By date, the site's last hand-made list ends
   at build 0.49.200, so STC-50 would be missing from the form.

## B7. Does not cover

- The 13 player lines of STC-51 are my short form of that file's own claims. I did not open the app. The owner of B-1 reads each against its source
  line. Two fixes from "Defects Fixed" (the weapon feat at creation, the Aldori Swordlord at level up) are left out: they were found by the
  package's own screen run, and I did not find out whether any released build had them.
- How the app shows a fenced block in its update notes was not checked. The raw text can appear to a tester.
- Whether GitHub makes the check a must for a merge: `gh api repos/{owner}/{repo}/rules/branches/develop` listed no required checks; older branch protection was not read.
- The checker cannot see a false statement, a missing change, or a wrong game system. It holds the form only.
- I did not ask the site's agent if the three keys are enough.

---

# Appendix 1. The diff, tried on copies

Paths `skills/chassis/` = `~/.claude/skills/stc-bundle-authoring/`, `skills/overlay/` = `~/.claude/skills/stc-codex-overlay/`. Not applied
anywhere. Card B-1 takes the first four files, B-2 the three under `skills/`.

````diff
diff -ru a/.github/workflows/release-tooling-tests.yml b/.github/workflows/release-tooling-tests.yml
--- a/.github/workflows/release-tooling-tests.yml	2027-01-01 22:39:50.749359776 -0500
+++ b/.github/workflows/release-tooling-tests.yml	2027-01-01 22:40:30.196742387 -0500
@@ -8,6 +8,7 @@
     paths:
       - 'tools/release/**'
       - 'scripts/release/**'
+      - 'scripts/tranche/**'
       - 'schemas/update/**'
       - 'docs/stc/current-release.json'
       - '.github/workflows/publish-tester-release.yml'
@@ -17,6 +18,7 @@
     paths:
       - 'tools/release/**'
       - 'scripts/release/**'
+      - 'scripts/tranche/**'
       - 'schemas/update/**'
       - 'docs/stc/current-release.json'
       - '.github/workflows/publish-tester-release.yml'
@@ -43,7 +45,7 @@
         run: python3 -m pip install --quiet --no-cache-dir jsonschema==4.21.1 pytest
 
       - name: Python tooling tests (tools/release)
-        run: python3 -m pytest tools/release -q
+        run: python3 -m pytest tools/release scripts/tranche/tests -q
 
       - name: Shell self-tests (scripts/release)
         run: |
diff -ru a/docs/stc/stc-51-ui-testing-fixes/release-notes.md b/docs/stc/stc-51-ui-testing-fixes/release-notes.md
--- a/docs/stc/stc-51-ui-testing-fixes/release-notes.md	2027-01-01 22:39:50.754359951 -0500
+++ b/docs/stc/stc-51-ui-testing-fixes/release-notes.md	2027-01-01 22:40:30.212742948 -0500
@@ -16,6 +16,26 @@
 let in. The plan holds 63 cards (`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count']['all'])"`); the state of each is in `progress.md`, "Status matrix". The screen-test
 set ran once on the final code: `artifacts/E8/screen-test-run.md`.
 
+## What changed for a player
+
+```json player-changes
+[
+  {"system": "rule-packs", "since": "0.51.209", "text": "A character of a rule pack is now in the same Load list as every other character, with a preview, Load, Delete, Clone, Export and Import."},
+  {"system": "rule-packs", "since": "0.51.209", "text": "A rule pack's own printed form can now show dots, boxes or crosses that the app fills in."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Import from PCGen is closer to the source: item bonuses are not counted twice, and templates, traits, awards, charged items and weights land where they belong."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "The attack lines show every attack of a full attack, and each range band with its distance and its number."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Exotic weapons, weapon feats, two-handed grips and attacks with a weapon and a shield follow the rules more closely."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Skill bonuses of one type no longer stack by mistake, and the Skills panel shows every rank its total counts."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Every class of the Advanced Class Guide gives its class-skill bonus, also to a multiclass character."},
+  {"system": "starfinder-1e", "since": "0.51.209", "text": "An award of a skill rank on a skill you choose now counts as a rank."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Languages are in one field that wraps, on the screen, in the Biography tab and on the printed sheet."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "The printed sheet gives the rules text of every feat, full attacks with range bands, and all weapons you carry: those in hand on page 1, the others on page 2."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Books are named by their titles, not by codes, in the equipment, spell, feat and intelligent item lists."},
+  {"system": "pathfinder-1e", "since": "0.51.209", "text": "A character with both grit and panache shows one combined pool, on the screen and on the print."},
+  {"system": "all", "since": "0.51.209", "text": "Changing tabs on a loaded character is much faster. Right after a character opens, the first tab click can wait some seconds."}
+]
+```
+
 ## User-Visible Changes
 
 - **One Load list.** A saved rule-pack character is a row in the same list as every other character: one sort order,
diff -ru a/scripts/tranche/tests/test_validate_tranche_notes.py b/scripts/tranche/tests/test_validate_tranche_notes.py
--- a/scripts/tranche/tests/test_validate_tranche_notes.py	2027-01-01 22:39:50.745359636 -0500
+++ b/scripts/tranche/tests/test_validate_tranche_notes.py	2027-01-01 22:40:30.196742387 -0500
@@ -62,7 +62,15 @@
 
 def _valid_notes_body() -> str:
     sections = "\n\n".join(f"## {name}\n\n- _placeholder line._" for name in REQUIRED_SECTIONS)
-    return sections + "\n"
+    return f"---\nbundle_id: STC-51\n---\n\n{sections}\n\n{_player_part([_change()])}"
+
+
+def _change(**over) -> dict:
+    return {"system": "pathfinder-1e", "since": "0.51", "text": "Every feat prints its rules text."} | over
+
+
+def _player_part(changes) -> str:
+    return f"## What changed for a player\n\n```json player-changes\n{json.dumps(changes)}\n```\n"
 
 
 def _valid_manifest_yaml(tranche_id: str = "2.5") -> str:
@@ -307,5 +315,41 @@
             )
 
 
+class PlayerPart(unittest.TestCase):
+    """The program-readable player part: one block, three keys, player words, a build of this package."""
+
+    def _report(self, body: str) -> dict:
+        with tempfile.TemporaryDirectory() as tmp:
+            notes = Path(tmp) / "release-notes.md"
+            _write_release_notes(notes, body)
+            result = _run_validator("--release-notes-path", str(notes), cwd=Path(tmp))
+            report = json.loads(result.stdout.strip().splitlines()[-1])
+            self.assertEqual(result.returncode == 0, report["status"] == "ok")
+            return report
+
+    def _with(self, part: str) -> dict:
+        return self._report(_valid_notes_body().replace(_player_part([_change()]), part))
+
+    def test_good_parts_pass_and_are_counted(self) -> None:
+        for changes in ([], [_change()], [_change(since="0.51.209"), _change(system="all")]):
+            report = self._with(_player_part(changes))
+            self.assertEqual((report["status"], report["player_changes"]), ("ok", len(changes)), report)
+
+    def test_a_missing_doubled_or_unreadable_part_fails(self) -> None:
+        good = _player_part([_change()])
+        for part in ("", good + good, "## What changed for a player\n\nSee above.\n",
+                     good.replace("}]", "},]"), _player_part({"changes": []})):
+            self.assertEqual(self._with(part)["status"], "error", part)
+
+    def test_a_bad_entry_fails(self) -> None:
+        for bad in ({"system": "pathfinder"}, {"since": "0.50"}, {"since": "next"}, {"text": ""},
+                    {"text": "x" * 301}, {"text": "Fixed CODEX-520."}, {"text": "See docs/packs/README.md."},
+                    {"text": "two\nlines"}, {"kind": "fix"}):
+            self.assertEqual(self._with(_player_part([_change(**bad)]))["status"], "error", bad)
+
+    def test_the_notes_need_a_package_number(self) -> None:
+        self.assertEqual(self._report(_valid_notes_body().replace("bundle_id: STC-51", ""))["status"], "error")
+
+
 if __name__ == "__main__":
     unittest.main()
\ No newline at end of file
diff -ru a/scripts/tranche/validate-tranche-notes.py b/scripts/tranche/validate-tranche-notes.py
--- a/scripts/tranche/validate-tranche-notes.py	2027-01-01 22:39:50.739359426 -0500
+++ b/scripts/tranche/validate-tranche-notes.py	2027-01-01 22:40:30.195742352 -0500
@@ -10,6 +10,9 @@
     titles, branch names, or file paths.
   - The referenced release-notes.md must contain every required H2 section,
     in canonical order, with no empty section.
+  - The notes hold one "What changed for a player" section with one fenced block
+    ```json player-changes: a JSON list, one object per change, with exactly the
+    keys system, since and text. An empty list says: nothing changed for a player.
   - The validator refuses to invent, fall back to defaults, or coerce partial
     inputs into success. It exits non-zero on any failure and always prints a
     final single-line JSON report on stdout.
@@ -38,6 +41,17 @@
     "Update Eligibility",
 ]
 
+PLAYER_SECTION = "What changed for a player"
+PLAYER_BLOCK_RE = re.compile(r"^```json player-changes\n(.*?)^```$", re.M | re.S)
+# The ids of src/rules_core/game_system.rs, and two that name no one built-in system.
+PLAYER_SYSTEMS = ("pathfinder-1e", "starfinder-1e", "<third-system-id>", "rule-packs", "all")
+# A build that exists (0.51.209), or the line (0.51) = the first build of that line.
+SINCE_RE = re.compile(r"^0\.([0-9]+)(?:\.[0-9]+)?$")
+BUNDLE_RE = re.compile(r"^bundle_id: *STC-0*([0-9]+) *$", re.M)
+# Player words only: no card, package or decision id, no path, no code mark.
+NOT_PLAYER_WORDS_RE = re.compile(r"`|\n|\b(?:CODEX|STC|SD|D|T)-[0-9]|\bE[0-9]+\.[0-9]|\b(?:docs|src|apps|scripts)/")
+MAX_PLAYER_TEXT = 300
+
 VALID_CHANNELS = ("alpha", "beta", "stable")
 VALID_SCHEMA_VERSION = "v1"
 TRANCHE_PREFIX = "tranche-"
@@ -167,6 +181,44 @@
     return [s for s in REQUIRED_SECTIONS if s in found_headings]
 
 
+def _validate_player_changes(text: str, errors: List[str]) -> Optional[int]:
+    """Check the player part. Returns its number of changes, or None when it cannot be read."""
+    bodies = ["\n".join(body) for name, body in _parse_sections(text) if name == PLAYER_SECTION]
+    blocks = PLAYER_BLOCK_RE.findall("\n".join(bodies) + "\n")
+    if len(bodies) != 1 or len(blocks) != 1 or len(PLAYER_BLOCK_RE.findall(text + "\n")) != 1:
+        errors.append(
+            f"the notes need one '## {PLAYER_SECTION}' section with one ```json player-changes block"
+        )
+        return None
+    try:
+        changes = json.loads(blocks[0])
+    except ValueError as exc:
+        errors.append(f"player-changes is not JSON: {exc}")
+        return None
+    if not isinstance(changes, list):
+        errors.append("player-changes must be a JSON list (empty: nothing changed for a player)")
+        return None
+    bundle = BUNDLE_RE.search(text)
+    if not bundle:
+        errors.append("the notes need a 'bundle_id: STC-<n>' line; each 'since' is checked against it")
+    for n, change in enumerate(changes, 1):
+        where = f"player-changes entry {n}"
+        if not isinstance(change, dict) or set(change) != {"system", "since", "text"}:
+            errors.append(f"{where}: needs exactly the keys system, since and text")
+            continue
+        if change["system"] not in PLAYER_SYSTEMS:
+            errors.append(f"{where}: system must be one of {', '.join(PLAYER_SYSTEMS)}")
+        since = SINCE_RE.match(str(change["since"]))
+        if not since or (bundle and since[1] != bundle[1]):
+            errors.append(f"{where}: since must be 0.<package number> or 0.<package number>.<build>")
+        words = change["text"]
+        if not isinstance(words, str) or not words.strip() or len(words) > MAX_PLAYER_TEXT:
+            errors.append(f"{where}: text must hold 1 to {MAX_PLAYER_TEXT} characters")
+        elif NOT_PLAYER_WORDS_RE.search(words):
+            errors.append(f"{where}: text must be one line in player words: no id, path or code mark")
+    return len(changes)
+
+
 # ---------------------------------------------------------------------------
 # Report emission
 # ---------------------------------------------------------------------------
@@ -190,6 +242,7 @@
         "release_notes_path": None,
         "spec_domain": None,
         "required_sections_found": [],
+        "player_changes": None,
     }
 
     if not manifest_arg and not notes_arg:
@@ -300,6 +353,7 @@
             else:
                 found = _validate_release_notes(text, errors)
                 report["required_sections_found"] = found
+                report["player_changes"] = _validate_player_changes(text, errors)
 
     if errors:
         for e in errors:
diff -ru a/skills/chassis/SKILL.md b/skills/chassis/SKILL.md
--- a/skills/chassis/SKILL.md	2027-01-01 22:39:50.762360232 -0500
+++ b/skills/chassis/SKILL.md	2027-01-01 22:40:30.215743053 -0500
@@ -1,7 +1,7 @@
 ---
 name: stc-bundle-authoring
 description: Author or audit an STC bundle at the chassis level — every project's STC process must conform to this skill's chassis ceremony (the 14-file canonical set, ordering rule, canonical directory naming `stc-<##>-<description>`, forward-scope extraction as planning entry point, per-cycle receipt shape, the orchestrator/executor boundary, the three-status vocabulary, the blocker-vs-deferral doctrine, retrospective event logging via the co-located `retro.py` tool). Project-specific machinery (branches, dispatcher, license handling, workflow input shape, build/test commands) lives in a separate overlay skill (e.g., stc-codex-overlay, stc-vacations-overlay). Always load this skill first, then exactly one overlay. Use when authoring a new STC bundle, auditing one in progress, naming a successor bundle number, checking a workflow-instruction.md dispatch cycle for protocol violations, or asking what a prior bundle pushed forward.
-version: 1.7.2
+version: 1.8.0
 author: god-emporer
 license: MIT
 platforms: [linux, macos]
@@ -15,6 +15,10 @@
       - stc-lifecycle-routing
       - workflow-instruction-doctrine
     version_history:
+      - version: 1.8.0
+        date: 2027-01-01
+        note: |
+          + `release-notes.md` must hold the section "What changed for a player" in the overlay's program-readable form, checked before the merge request opens (Codex STC-52 intake ruling 10: the agent of a public site works from it). The workflow template's closure step 5 says so.
       - version: 1.7.2
         date: 2026-12-16
         note: |
@@ -191,7 +195,7 @@
 | `content-unit-inventory.md` | Per-unit N-tuple describing whatever the bundle counts (records, endpoints, screens, content units) and its measured baseline. | operator |
 | `workflow-instruction.md` | Per-cycle dispatch procedure — orchestration mode, dual-audit gate, receipt schema, epic wrap-up, closure epilogue. Authored from `templates/workflow-instruction-template.md`. | operator |
 | `progress.md` | Live: cycle log + TODO + DONE + DISCOVERED + Status matrix + Open blockers. | dispatch tool (created on first cycle) |
-| `release-notes.md` | Generated at closure epic. | dispatch tool |
+| `release-notes.md` | Written in the closure epic, before the merge request opens. Holds one section "What changed for a player" in a form a program can read: what changed, which product line, since which build. The overlay gives the exact form and its checker. A package with no change for a player says so in that form; it never leaves the section out. | dispatch tool |
 | `artifacts/README.md` | Cycle-artifacts index (per-epic subdirectories + closure-readiness report). | operator-authored at package-construction time |
 | `artifacts/epic_<n>/<cycle-id>_cycle_receipt.md` | Per-cycle durable execution receipt (schema below). | dispatch tool (populated per cycle) |
 | `references/README.md` | Doctrine / skill / sibling-bundle reference index. | operator |
diff -ru a/skills/chassis/templates/workflow-instruction-template.md b/skills/chassis/templates/workflow-instruction-template.md
--- a/skills/chassis/templates/workflow-instruction-template.md	2027-01-01 22:39:50.768360442 -0500
+++ b/skills/chassis/templates/workflow-instruction-template.md	2027-01-01 22:40:30.216743088 -0500
@@ -497,7 +497,11 @@
 4. **Architecture-docs refresh, merge request, merge-conflict resolution** — the pipeline in
    `release-package-template.md §6`, unchanged by this section; that template covers the
    chassis-level closure steps, this file covers the per-cycle procedure they run inside.
-5. **Release notes and version bump**, per this bundle's own versioning convention.
+5. **Release notes and version bump**, per this bundle's own versioning convention. Both are in the
+   merge request of step 4, so write them before it opens. The notes hold the section "What changed
+   for a player" in the overlay's program-readable form (what changed, which product line, since which
+   build), and the overlay's checker passes on them. This is a gate, not a style rule: a reader outside
+   this repo works from that section alone.
 
 ## 12. Standing lessons (carried from prior bundles' retrospectives)
 
diff -ru a/skills/overlay/SKILL.md b/skills/overlay/SKILL.md
--- a/skills/overlay/SKILL.md	2027-01-01 22:39:50.772360582 -0500
+++ b/skills/overlay/SKILL.md	2027-01-01 22:40:30.217743123 -0500
@@ -1,7 +1,7 @@
 ---
 name: stc-codex-overlay
 description: Codex project overlay for the STC chassis (load after `stc-bundle-authoring`). Defines the Codex binding: bundle directory follows the chassis canonical pattern `stc-<##>-<description>` under `docs/stc/`, `tranche-N` branch + `codex-tranche-N` per-bundle board model, `Workflow`-orchestrator dispatch shape, reach-gate doctrine, OGL/PI license-stripping, class-grant overlap, recently-published precedence, cross-bundle reference audit, Honcho duracon rule for operator-pinned durable directives, <a third-party publisher> tier license gate, PCGen oracle pinning. Use when authoring or auditing any Codex STC bundle, or when the operator names a successor bundle number on the Codex project.
-version: 1.4.2
+version: 1.5.0
 author: god-emporer
 license: MIT
 platforms: [linux, macos]
@@ -15,6 +15,10 @@
       - architecture-truth-up
       - workflow-instruction-doctrine
     version_history:
+      - version: 1.5.0
+        date: 2027-01-01
+        note: |
+          + §17, the run record: the form of "What changed for a player" in `release-notes.md` and its checker (STC-52 intake ruling 10).
       - version: 1.4.2
         date: 2026-12-13
         note: |
@@ -274,6 +278,33 @@
 
 Cost, for the question: the STC-49 refresh needed 12 agents and about 1.2 million tokens for 249 uncached documents.
 
+## 17. The run record: "What changed for a player" (operator-pinned 2026-12-29)
+
+Every package's `release-notes.md` has the section `## What changed for a player`, between `## Summary` and
+`## User-Visible Changes`. It holds one fenced block that a program reads (the agent of the public site does):
+
+    ```json player-changes
+    [
+      {"system": "pathfinder-1e", "since": "0.51.209", "text": "Every feat prints its rules text."}
+    ]
+    ```
+
+- One object per change a player can notice, most important first. Exactly three keys.
+- `system`: `pathfinder-1e`, `starfinder-1e`, `<third-system-id>` (the ids of `src/rules_core/game_system.rs`),
+  `rule-packs` or `all`. A new game system adds its id to the checker.
+- `since`: the first build that holds the change. The build number of the closing merge is not known before the merge;
+  write `0.<package number>` then, which means "the first build of that line". Write `0.<package number>.<build>` for a
+  change that an earlier merge of the package already shipped.
+- `text`: one line in player words, 300 characters at most. No card, decision or file name.
+- Nothing changed for a player: the block holds `[]`.
+- "User-Visible Changes" stays: it is the long form with the evidence.
+
+Checker: `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path <file>`. The pull request check
+(`check-release-manifest.yml`) and the build (`publish-tester-release.yml`) run it on the notes that
+`docs/stc/current-release.json` names. The closure card runs it first and puts its last line in the receipt.
+
+Read it: `awk '/^```json player-changes$/{f=1;next} /^```$/{f=0} f' docs/stc/<package>/release-notes.md`
+
 ## Cross-references
 
 - `stc-bundle-authoring` — chassis (always load first).
````

# Appendix 2. The count scripts

`kinds.py`:

````python
"""Count the rule kinds of the sheet-rule language: in the schema, and used in a set of rule files.
usage: kinds.py schema | use <dir>... """
import json,sys,os,collections
S='schemas/rules/sheet_rule.schema.json'
d=json.load(open(S)); defs=d.get('$defs') or d.get('definitions')
def names(s):
    v=[]
    for o in s.get('oneOf',s.get('anyOf',[])):
        v+= o.get('enum') or ([o['const']] if 'const' in o else o.get('required') or ['?'])
    return v+s.get('enum',[])
enums={n:names(s) for n,s in defs.items() if names(s)}
enums['$fields:SheetRule']=list(d['properties'])
if sys.argv[1]=='schema':
    t=0
    for n,v in sorted(enums.items()): t+=len(v); print(n,len(v),' '.join(v))
    print('enums',len(enums)-1,'variants',t-len(d['properties']),'fields',len(d['properties']))
    sys.exit()
# typed walk: follow the schema so that equal variant names in two enums stay apart
use=collections.Counter(); nf=nr=0
def deref(s):
    while True:
        r=s.get('$ref') or (s.get('allOf') or [{}])[0].get('$ref')
        if not r: return s,None
        n=r.split('/')[-1]
        return defs[n],n
def walk(s,v,name=None):
    if v is None: return
    n=None
    if '$ref' in s or 'allOf' in s: s,n=deref(s)
    if n in enums:
        k=v if isinstance(v,str) else (next(iter(v)) if isinstance(v,dict) and v else None)
        use[(n,k)]+=1
        if isinstance(v,dict):
            for o in s.get('oneOf',s.get('anyOf',[])):
                if k in o.get('properties',{}): walk(o['properties'][k],v[k])
        return
    if 'anyOf' in s or 'oneOf' in s:
        for o in s.get('anyOf',s.get('oneOf',[])):
            if o.get('type')=='null':
                if v is None: return
                continue
            return walk(o,v)
    if isinstance(v,list):
        it=s.get('items') or s.get('prefixItems')
        pf=s.get('prefixItems')
        if isinstance(it,list): pf=it
        for i,x in enumerate(v):
            sub=pf[i] if pf and i<len(pf) else (s.get('items') if isinstance(s.get('items'),dict) else None)
            if sub: walk(sub,x)
    elif isinstance(v,dict):
        for k,x in v.items():
            if k in s.get('properties',{}): walk(s['properties'][k],x)
top=d
for a in sys.argv[2:]:
    for r,ds,fs in os.walk(a):
        ds[:]=[x for x in ds if not x.startswith('_')]
        for f in fs:
            if f.endswith('.json') and not f.startswith('_'):
                nf+=1
                for rule in json.load(open(os.path.join(r,f))):
                    nr+=1
                    for k in rule: use[('$fields:SheetRule',k)]+=1
                    walk(top,rule)
print('files',nf,'rules',nr)
tot=sum(len(v) for n,v in enums.items() if n[0]!='$')
print('variants used',sum(1 for n,k in use if n[0]!='$'),'of',tot)
for n,v in sorted(enums.items()):
    print(n,' '.join(f'{k}={use.get((n,k),0)}' for k in v))
bad=[x for x in use if x[1] not in enums[x[0]]]
print('unknown',bad)
````

`heads.py`:

````python
"""Token types per parked system against the converter's mapping table. usage: heads.py <system or corpus dir>... """
import json,os,sys,collections
D=json.load(open('data/token_mapping/mapping-table.v1.json'));cov={}
for r in D['rows']:
    cov[r['token_type']]=r
    for h in r.get('covers_token_heads') or []: cov.setdefault(h,r)
def head(k,v):
    k=k.strip()
    if k.startswith('!PRE'): return '!PRE*'
    if k=='BONUS':
        return 'BONUS:'+v.split('|')[0].split('=')[0].strip()
    return k
def mapped(h):
    if h=='!PRE*': return True
    if h.startswith('BONUS:WEAPONPROF'): return True
    if h in('BONUS:SPELLCASTMULT',): return True
    return h in cov or any(h in [p.strip().split(' ')[0].rstrip(':') for p in t.split('/')] for t in cov)
per=[]
for d in sys.argv[1:]:
    c=collections.Counter();n=0
    for r,_,fs in os.walk(d):
        for f in fs:
            if f in('book.json','LICENSE.json') or not f.endswith('.json'): continue
            try:x=json.load(open(os.path.join(r,f)))
            except Exception:continue
            if not isinstance(x,dict) or 'data' not in x: continue
            n+=1
            for t in x['data'].get('raw_tokens') or []: c[head(t['key'],str(t.get('value') or ''))]+=1
    per.append(set(c))
    un=[(h,c[h]) for h in c if not mapped(h)]; un.sort(key=lambda a:-a[1])
    print(d,'records',n,'token types',len(c),'tokens',sum(c.values()),'no row',len(un),sum(x[1] for x in un),un[:12])
u=set().union(*per)
print('union',len(u),'in all',len(set.intersection(*per)),'in one only',sum(sum(h in p for p in per)==1 for h in u))
````

`cover.py`:

````python
"""DRAFT: share of rules whose every kind the pack language says today, by the draft verdicts. usage: cover.py <dir>..."""
import json,sys,os,collections
YES={
'Expr':'Const AbilityMod AbilityScore Size BaseSize SizeMod HitDice ChallengeRating BaseAttack BaseSave SkillRanks SkillTotal Speed Var Sum Mul Div Min Max Floor Ceil KeyAbilityMod',
'Applies':'Always Never Compare',
'BonusTarget':'Ac Attack Hp Initiative Cmb Cmd Dr Ability Skill Save BaseSave BaseAttack Eac Kac Stamina Resolve Speed Vision SpellCell SpellsKnown Pool Other',
'Effect':'','SheetValue':'Number Dice Text','StackMode':'Stack','Granter':'Choice',
'OptionSet':'Schools Deities Domains Equipment Skills Weapons Spells Languages Templates Classes Races'}
exec(open(os.path.join(os.path.dirname(__file__),'kinds.py')).read().split("# typed walk")[0].replace("if sys.argv[1]=='schema'","if False"))
E0={e:set(v.split()) for e,v in YES.items()}
for e in E0:
    assert E0[e]<=set(enums[e]),(e,E0[e]-set(enums[e]))
print('draft verdicts',{e:(len(E0[e]),len(enums[e])) for e in E0},sum(map(len,E0.values())),sum(len(enums[e]) for e in E0))
body=open(os.path.join(os.path.dirname(__file__),'kinds.py')).read().split("# typed walk")[1].split("top=d")[0]
use=collections.Counter();exec("#"+body)
n=full=textonly=0;why=collections.Counter();only=collections.Counter()
for a in sys.argv[1:]:
    for r,ds,fs in os.walk(a):
        ds[:]=[x for x in ds if x[0]!='_']
        for f in fs:
            if not f.endswith('.json') or f[0]=='_': continue
            for rule in json.load(open(os.path.join(r,f))):
                n+=1;use.clear();walk(d,rule)
                miss={f'{e}.{k}' for e,k in use if e in E0 and k not in E0[e]}
                if not miss: full+=1
                for m in miss: why[m]+=1
                if len(miss)==1: only[next(iter(miss))]+=1
print('rules',n,'all kinds yes',full,f'{100*full/n:.1f}%')
print('kinds that block, by rules',why.most_common(14));print('sole blocker',only.most_common(8))
````

