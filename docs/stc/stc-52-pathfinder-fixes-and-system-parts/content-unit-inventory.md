---
title: STC-52 — content-unit inventory
artifact_type: content-unit-inventory
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — content-unit inventory

What this package counts, and each baseline at package build. Every figure was printed by the command beside it on
2027-01-02 UTC, on `tranche-52` at `88bceb19d6d` (`git rev-parse --short HEAD`), unless the row says "the scout's"
or "estimate". A baseline the package has not measured says "measured by card <id>"; it is not guessed here. Figures
from the PCGen data are at the pin `7f818006e37` (`PCGEN_ORACLE_SHA` in `scripts/pcgen-oracle-pin.env`).

`PLAN` stands for `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json`, and `TOOLS`
for `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools`. Put the full path in their
place before you run a command.

## 1. The package

| Unit | Baseline | Command |
|---|---|---|
| Intake rulings | 13 | `grep -c -E '^[0-9]+\. \*\*' docs/stc/stc-52-intake.md` |
| Problem rows of the operator's test | 5 (P1 to P5) | `grep -c -E '^\| P[0-9] \|' docs/stc/stc-52-intake.md` |
| Cards | 26: 6 for P1 to P5, 5 other fixes, 3 tools, 9 planning, 3 closure | `python3 -c "import json;print(json.load(open('PLAN'))['card_count'])"` |
| Epics | 7 (E1 to E7) | `python3 -c "import json;print(len(json.load(open('PLAN'))['epics']))"` |
| Cards by model tier | 21 opus, 5 sonnet, of 26 | `python3 -c "import json,collections;print(collections.Counter(c['tier'] for e in json.load(open('PLAN'))['epics'] for c in e['cards']))"` |
| Cards by size | 16 medium, 10 small, of 26 (sizes are estimates; no card was timed) | the same command with `c['size']` |
| Files with more than one owner | 25 | `python3 -c "import json;print(len(json.load(open('PLAN'))['serial_files']))"` |
| Open questions for the operator | 15 (O-1 to O-15) | `python3 -c "import json;print(len(json.load(open('PLAN'))['open_for_operator']))"` |
| Items pushed to STC-53 at package build | 34 | `python3 -c "import json;print(len(json.load(open('PLAN'))['later_package']))"` |
| Intake parts with no card, each with its reason | 8 | `python3 -c "import json;print(len(json.load(open('PLAN'))['items_without_card']))"` |
| Cards of the tag `STC-52-intake` | 6, read on 2027-01-01 | a YouTrack search, `project: CODEX tag: STC-52-intake`; not a shell command (`decisions.md` D-4) |
| Open cards of the tag `STC-50-todo` | 58, read on 2027-01-01; 2 join this package, 56 go to STC-53 | a YouTrack search, `project: CODEX tag: STC-50-todo #Unresolved`; not a shell command (`decisions.md` D-4) |

**Target at closure:** 26 of 26 cards `Done`, or a planning card moved under ruling 12 and counted in
`later_package`.

## 2. Whole-list casters (E2.1 to E2.4)

| Unit | Baseline | Command |
|---|---|---|
| Class names in the hand-written set of the creation screen | 7 | `sed -n 49p apps/desktop/src/characterHub/spellDialogModel.ts \| grep -o "'[a-z]*'" \| wc -l`; the line is found by `grep -n WHOLE_LIST_CASTERS apps/desktop/src/characterHub/spellDialogModel.ts` |
| PCGen class lines of the Pathfinder folder that state the whole list (`KNOWNSPELLS` with a `LEVEL` of 1 or more) | 11 | `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"; grep -rh "KNOWNSPELLS:" "$PCGEN_CORPUS_ROOT/pathfinder" --include='*class*.lst' \| grep -c 'LEVEL=[1-9]'` |
| PCGen class lines with `KNOWNSPELLS` and only `LEVEL=0` (not whole-list) | 6 | the same command with `grep -vc 'LEVEL=[1-9]'` at the end |
| Converted class records that carry the fact `KnowsWholeList` | 0 | `git grep -l KnowsWholeList -- data/sheet_rules \| wc -l` |
| Code files that name the new reader or the new DTO field | 0 | `git grep -l -i 'knows_whole_list\|knowsWholeList' -- apps src crates \| wc -l` |
| Classes that E2.1's test names | 15: 8 must answer true, 7 false | counted from the two lists in `epic-breakdown.md`, E2.1, item 3 |
| Spells on the druid list, all levels | 547 | `python3 TOOLS/count_class_list.py druid 6`, first line |
| Spells a druid of class level 11 knows (spell levels 0 to 6) | 474 of the 547; per level from 0: 14, 89, 102, 95, 73, 56, 45 | the same line |
| Of those, in the Core Rulebook table | 135 of 474 | the same command, second line |
| The same for a cleric (levels 0 to 6) | 619 of 717 | `python3 TOOLS/count_class_list.py cleric 6`, first line |
| The same for a shaman (levels 0 to 6) | 373 of 442 | `python3 TOOLS/count_class_list.py shaman 6`, first line |
| A ranger's whole list (levels 1 to 4) | 264 | `python3 TOOLS/count_class_list.py ranger 4`, first line |
| Druid keys at levels 0 to 6 that are an internal stand-in name | 4 of 474 | `python3 TOOLS/p4pages.py \| grep 'masked names' \| grep -o 'Codex-Named Unit' \| wc -l` |
| Spell lines in the druid sample | 3 | `grep -a -c '^SPELLNAME:' "$(ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg \| head -1)"` |
| Printed pages of the 474 lines, US Letter, two columns | about 4.4 to 5.5, an estimate from letter widths; no PDF was made | `python3 TOOLS/p4pages.py \| head -2` |
| Printed pages of the druid sample's sheet | measured by card E2.4 | |
| Spells listed on the druid sample's Spells tab, per level | measured by card E2.3 | |
| Time the Spells tab needs with that list | measured by card E2.3 | |

By the two `grep` commands of the table: the scout names 8 Pathfinder classes of the 11 lines (adept, antipaladin, cleric, druid, paladin, ranger, shaman,
warpriest), one monster's own class and two classes of other publishers. The scout names 4 classes with `LEVEL=0`
only; the command prints 6 lines. The difference was not read line by line; E2.1 reads it.

**Target at closure:** the hand-written set is gone (`grep -rn WHOLE_LIST_CASTERS apps/desktop/src` prints
nothing); `list_class_spell_levels` answers for the 15 named classes as E2.1's test says; no shown or printed name
starts with `Codex-Named Unit`.

## 3. Gates (E3.1, CODEX-517) and the luck pool (E3.2, CODEX-516)

| Unit | Baseline | Command |
|---|---|---|
| Gates that ask for at least N of fewer than N items, Pathfinder tree | 51 gates in 23 files (21 file names: two names are in two folders each) | `python3 TOOLS/walk.py data/sheet_rules \| head -1` |
| The same, Starfinder tree | 1 gate in 1 file | `python3 TOOLS/walk.py data/starfinder-1e \| head -1` |
| Of the 51, gates under "not" (a repeat limit that never works today) | 5 of 51 | `python3 TOOLS/walk.py data/sheet_rules \| awk -F' [\|] ' 'NR>1 && $3 ~ /Not/' \| wc -l` |
| Gates with a type term whose count is at or below the item count (not in E3.1) | 63 gates in 56 files | `python3 TOOLS/walk_wider.py data/sheet_rules \| head -1` |
| Chooser feats the engine knows (E3.3) | 15 | `awk '/pub const CHOOSER_FEAT_CONTRACTS/,/^];/' src/rules_core/feat_effects.rs \| grep -c 'feat_key:'` |
| Pinned record counts that move with the luck display record | measured by card E3.2 | |

**Target at closure:** both walks print `0 gates`. The 63 wider gates are not a target; they are in `later_package`.

## 4. The create form and the screen rows (E1.1, E1.2, E7.1)

| Unit | Baseline | Command |
|---|---|---|
| Screen-test rows | 326 | `python3 -c "import json;d=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows'];print(len(d),sum(any(s.get('op')=='click' and s.get('target')=='Create character' for s in r.get('steps',[])) for r in d))"`, first number |
| Rows that click "Create character" | 46 of 326 | the same command, second number |
| Of the 46, Pathfinder rows | 21, the scout's split; counted again by card E7.1 | |
| Lines about a creature held back by rule | about 91, an estimate from the data files, not the app's own count | `python3 TOOLS/count_withheld.py . \| tail -1` |
| The same, by the app's own test | measured by card E1.1 | |
| Workflows that run the screen tests | 0 | `grep -n -E 'ui-smoke' .github/workflows/*.yml \| wc -l` |

**Target at closure:** 0 lines about a withheld creature in a healthy checkout; every changed or new row green in
one run (E7.1).

## 5. Tools (E4.1, E4.2, E4.3)

| Unit | Baseline | Command |
|---|---|---|
| Python script test files | 113 | `git ls-files 'scripts/tests/test_*.py' \| wc -l` |
| Of those, named in no `verify.sh` stage | 93 of 113 | `for f in scripts/tests/test_*.py; do grep -v '^ *#' scripts/verify.sh \| grep -q "$(basename $f)" \|\| echo $f; done \| wc -l` |
| Script tests that are red today | measured by card E4.3 | |
| Shell self-tests (not in E4.3) | 6 | `git ls-files 'scripts/tests/test_*.sh' \| wc -l` |
| Exit code of the ruled-rows check | 1, with `stale: explained_desktop.tsv` | `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check; echo $?` |
| Display number of two agent names of STC-51 | 88 for both | `for a in stc51-e8-1f stc51-e8-1p; do echo $a $(( 60 + $(cksum <<<"$a" \| cut -d' ' -f1) % 30 )); done` |
| Logged firings of the launch limit | 9 retro events under 3 keys | `cat docs/retro/events/*.jsonl \| grep -cE '"recurrence_key": "(ui-smoke-cold-build-launch-timeout\|cold-build-launch-timeout\|screen-test-launch-timeout)"'` |
| Rows of the test inventory | 1,465 | `awk 'NR>1' docs/testing/test-inventory.tsv \| wc -l` |

**Target at closure:** the ruled-rows check exits 0; the two names get two displays; the PR check prints
`Ran N tests ... OK` for the script tests, with N from the job.

## 6. The owner map (E5.1 to E5.4)

| Unit | Baseline | Command |
|---|---|---|
| Owner map files in the repo | 0 | `git ls-files scripts/owner-map.toml scripts/owner_map.py \| wc -l` |
| Tracked files | 254,965 at `520d2e39866` (254,923 before the package's own commits) | `git ls-files \| wc -l` |
| Tracked files that no rule of the scout's draft places | 0 of 254,965 | `python3 "$T"/owner_map.py count`, the line `total`: it equals `git ls-files \| wc -l`. `$T` is the copy outside the repo that the command of `decisions.md` D-30 makes; run at the review |
| Tracked files that only a catch-all rule of the draft places | 1,546 of 254,965 | `python3 "$T"/replay.py`, last line, with `$T` as above; run again at the review |
| Globs of the draft that match no file | 3 | the same `owner_map.py count` run, the line `dead globs` |
| Commits dated 2026-12-01T00:00:00Z to 2027-01-02T00:00:00Z that changed a file outside the records, no merges | 1,104 | `python3 "$T"/replay.py`, first line; the whole command is in `decisions.md` D-30 (it puts the folder word back in a copy outside the repo) |
| Of those, commits that touch a shared part | 575 of 1,104 | the same `python3 "$T"/replay.py` run, fourth line: the rows whose second value is `True` sum to 575 |
| Of those, commits that touch exactly one part | 555 of 1,104 | the same `python3 "$T"/replay.py` run, second line |
| Lines of `character_hub.rs` | 29,165 | `wc -l apps/desktop/src-tauri/src/character_hub.rs` |
| Commits on that file since 2026-12-01, no merges | 115 | `git log --since=2026-12-01 --no-merges --format=%h -- apps/desktop/src-tauri/src/character_hub.rs \| wc -l` |
| Parked systems | 10 | `ls data/pcgen-systems \| wc -l` |

The draft's copy in `TOOLS/owner-map-draft/` holds a stand-in for the third system's folder word, so it does not run
as committed. The command of `decisions.md` D-30 puts the word back in a copy outside the repo; the three replay
rows and the catch-all row were run that way at the review, with fixed times in the script. The scout's own figures
were 1,091, 563 and 546: its window had no clock time and moved with the time of day. The two `owner_map.py count`
rows were run again the same way. The 3 globs that
match no file are a fault of the draft: `validate` of E5.1 must fail on each until it is fixed.

**Target at closure:** `python3 scripts/owner_map.py validate` exits 0; `count` prints a total equal to
`git ls-files | wc -l`; 0 files with no rule. The number of catch-all files is reported, not held to a target.

## 7. The one rule-data language (E6.1 to E6.3)

| Unit | Baseline | Command |
|---|---|---|
| Enums, kinds and fields of the sheet-rule language | 25 enums, 210 kinds, 19 fields of one rule | `python3 TOOLS/kinds.py schema \| tail -1` |
| Rule files and rules in the Pathfinder tree | 70,101 files, 101,468 rules | `python3 TOOLS/kinds.py use data/sheet_rules \| head -1` |
| Kinds that the Pathfinder data uses | 197 of 210 | the same command, second line |
| Kinds with a draft verdict; of those `yes` | 108 of 210 judged; 63 of the 108 `yes` (a draft from reading, not proven) | `python3 TOOLS/cover.py data/sheet_rules/qadira_gateway_to_the_east \| head -1` |
| Kinds with a proven verdict | 0 of 210; measured by card E6.1 | |
| Rows of the pack-differences page that E6.3 gives a target | 13 | `grep -c '^\| [0-9]' docs/stc/stc-51-ui-testing-fixes/pack-differences.md` |

**Target at closure:** 210 of 210 kinds with exactly one verdict row, and the other direction counted
(`rule_kind_count.py --check` exits 0).

## 8. The run record (E6.4, E6.5, E7.2)

| Unit | Baseline | Command |
|---|---|---|
| Package folders with release notes | 31 of 43 | `ls docs/stc/*/release-notes.md \| wc -l`; `ls -d docs/stc/stc-*/ \| wc -l` |
| Release notes the validator refuses today | 9 of 31 (no gate reads them) | `for f in docs/stc/*/release-notes.md; do python3 scripts/tranche/validate-tranche-notes.py --release-notes-path $f >/dev/null 2>&1 \|\| echo $f; done \| wc -l` |
| Release notes with the player part | 0 of 31 | `grep -l '^## What changed for a player' docs/stc/*/release-notes.md \| wc -l` |
| Files outside `docs` that hold the version `0.51.0` | 12 | `git grep -l '0\.51\.0' -- . ':!docs' \| wc -l` |

**Target at closure:** the STC-51 notes and this package's notes hold the player part and pass the validator; no
file outside `docs` holds `0.51.0`.

## 9. Intake parts and their cards

From the key `serves` of each card in the card plan
(`python3 -c "import json,collections;m=collections.defaultdict(list);[m[s].append(c['id']) for e in json.load(open('PLAN'))['epics'] for c in e['cards'] for s in c['serves']];[print(k,'->',', '.join(v)) for k,v in m.items()]"`).

| Intake part | Cards |
|---|---|
| P1 | E1.1, E7.1 |
| P2 | E1.2, E7.1 |
| P3 | E2.1, E2.2, E7.1 |
| P4 | E2.1, E2.4 |
| P5 | E2.1, E2.3, E7.1 |
| Ruling 13 | E2.1, E2.2, E2.3, E2.4 |
| CODEX-517 | E3.1, E7.3 |
| CODEX-516 | E3.2, E7.3 |
| Row 5.10 | E3.3, E3.4, E7.1 |
| Row 5.8 | E3.5 |
| CODEX-521, the cold-build launch limit, CODEX-389 | E4.1 (CODEX-521 also E7.3) |
| CODEX-525 | E4.2, E7.3 |
| CODEX-178, row 5.13 | E4.3 (CODEX-178 also E7.3) |
| Row 5.15 | E4.3, E5.3, E6.5 |
| Ruling 1 | E5.1, E5.2, E5.3 |
| Ruling 4 | E5.1, E5.2, E5.3, E5.4 |
| Row 5.9 | E5.3, E6.3 |
| Ruling 7 | E6.1, E6.2 |
| Ruling 6, rows 5.1 to 5.4 | E6.3 |
| Ruling 10, item 8 | E6.4, E6.5, E7.2 (item 8: E6.5, E7.2) |
| CODEX-436 | E7.3 |

The intake parts with no card, and why, are the key `items_without_card` of the card plan. CODEX-473 is one of
them: a retrospective item, not a package item.

## 10. Does not cover

- Every baseline is a count over files. None was measured in the running app.
- The two YouTrack counts come from searches, read once on 2027-01-01 by the first author; they were not read again
  at this step.
- The draft owner map's figures were run from the scout's own folder outside the repo. That folder can be cleared;
  E5.1 proves the same counts with its own tool.
- The class lists were counted, not checked against the books.
- The page figures are estimates. No PDF was made.
- The release-notes count includes folders of closed packages; it says nothing about their content.
