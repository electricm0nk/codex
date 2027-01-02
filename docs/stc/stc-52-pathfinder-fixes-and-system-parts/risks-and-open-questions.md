---
title: STC-52 — risks and open questions
artifact_type: risks-and-open-questions
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — risks and open questions

## 1. Risks the run can heal itself

The card that meets one of these handles it inside its own scope and says so in its receipt.

| # | Risk | What the card does |
|---|---|---|
| R-1 | A cause in a scout record is a reading of code, not a proof | The card's first step repeats the steps. If the cause is another, it stops and reports. |
| R-2 | A line number from a scout has moved. They are of commit `6e652fbbff3` | The card reads the line again before it writes. |
| R-3 | A scout's figure is a claim | The card runs the command again and writes what it prints. A figure with no command stays an estimate. |
| R-4 | The converter's whole-tree write changes more files than the card names (E2.1, E3.1, E3.2) | The card lists every changed data file by kind. A file outside the named kinds is named with its reason. For E2.1 a diff past class records and stamps triggers the fallback of `decisions.md` D-8. |
| R-5 | `sheet_rule_convert -- --check` runs long on a loaded host (CODEX-435 reports over 40 minutes) | The card runs it in the background and does not treat a long run as a failure. |
| R-6 | The screen-test rows that click Create break between E1.2 and E7.1, by design | No workflow runs them. The work card leaves `spec.json` alone and names the rows; E7.1 changes them. |
| R-7 | Two cards land on `docs/testing/test-inventory.tsv` near the same time | The card that adds the row merges it after a fetch, takes the branch's file on a conflict, adds its row again and renders again (`decisions.md` D-22). |
| R-8 | The picker misses a test, because it searches by name | The card adds the tests it knows read its change. The PR check is the full run. |
| R-9 | A pinned record count moves when E3.2 adds a display record | E3.2 owns those pins and names each move with its old value, its new value and its command. |
| R-10 | Some Python script tests are red today; how many is not known (no gate ran them since STC-48) | E4.3 runs the set once first, lists each failure with its cause, and fixes it or deletes the test with its inventory row. A red test in a file another card owns is filed, not fixed there. |
| R-11 | A guarded word slips into the owner map or the run-record checker | The map uses `?` globs and `validate` proves each glob matches files. The checker reads the ids from `src/rules_core/game_system.rs`. The name guard runs on every diff. |
| R-12 | A cold desktop build runs past the launch limit before E4.1 is Done | The run sets `RUN_DESKTOP_LAUNCH_TIMEOUT=3600` and runs in the background. |
| R-13 | An old and a new copy of `driver.sh` on one host can meet on one display, because the old copy kills by display number | E4.1 lands before two cards run screen rows at one time. Until then the lead lets one screen run go at a time. |
| R-14 | The fourth cargo run waits at the door, because more cards start side by side than the host allows cargo runs (`grep -n 'MAX_CARGO=' scripts/run_tests.sh` shows the limit) | The door makes it wait; the agent stays in its turn and does not report a failure. |
| R-15 | A card cannot finish in its turn | It commits and pushes what it has and ends `partial`, with every remaining item named by cause. |

## 2. Risks the run cannot heal

| # | Risk | Why it needs someone else | Who |
|---|---|---|---|
| R-16 | The time. About 30 hours were left at package build, and no card was timed; both are estimates (`scope-draft.md`, "Time") | The checkpoints C0 to C3 decide by a command, not by a feeling. At C1 the lead drops the planning as one block (ruling 12). When E7.1 is complete the planning cut-off moves what is still open of E5 and E6, so late planning cannot hold the close. The longest chain is added up in `scope-draft.md`, "Time": about 25.7 hours by the estimates. | lead; the operator is told in one message |
| R-17 | E2.1 stands in front of five cards (E2.2, E2.3, E2.4, E3.1, E3.2), and it needs the pinned PCGen data and a whole-tree write | Checkpoint C0 switches it to the derived rule. That rule can make a wrong claim for a class whose known table is merely missing. | lead |
| R-18 | The threshold of C1 (4 of 6) rests on size estimates | If the estimates are wrong the call comes too early or too late. The lead may make the call earlier; it says so in `progress.md` with the count. | lead |
| R-19 | A card of the first goal is open when the time is up | It is a blocker, not a deferral. For an E3 card the lead asks the operator: hold the close, or move the card. A P card is never moved. | lead, then operator |
| R-20 | The list is long: 474 spells for a druid of class level 11, and about 4 to 6 printed pages by the scout's estimate (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py druid 6` gives the 474; the pages are an estimate) | Whether that is what the operator wants on paper is his call. The cards work on the picks of O-1 to O-4. A changed answer after the merge is a new card. | operator |
| R-21 | A proof is only as wide as its cases. The class lists were not checked for a wrong or missing spell. Domain spells, spirit magic and archetype changes are not in the derived list | No test here can see it. A wrong list on the alpha is a new card. | operator on the alpha |
| R-22 | The druid sample holds a feat that adds spells to the druid list. Codex does not apply it, so the sample's list misses spells | Building it is question O-5. The pick is the next package. | operator |
| R-23 | The derived rule or the new fact gives a wrong answer for a class that E2.1's test does not name | The test holds the classes it names. A class of another book is covered only by the fact from the source. | lead, then operator on the alpha |
| R-24 | A card's proof names a file that another card holds (`character_hub.rs`, the form, the sheet file) | The order of a shared file is the lead's. The card stops and asks for the turn. | lead |
| R-25 | E3.5's probe finds that a new pick screen must be built | The card ends `partial` with the import half done. The rest is a blocker for row 5.8; the lead asks the operator at once, when the receipt lands. C2 counts this card apart and does not drop the planning for it. | lead, then operator |
| R-26 | E4.3's last proof (a scratch commit turns the check red) needs the package pull request | It can only be done with E7.3. Until then E4.3 is `partial` with that one item named; it is not dispatched again, and that `partial` meets E7.2's wait. | lead |
| R-27 | After E5.2 merges into `develop`, every pull request into `develop` needs a `Write-scope:` line. A pull request of another session, opened before, turns red | The lead tells the operator at the merge. The other session adds the line to the body and runs the failed job again. That works only because the job reads the body fresh with `gh api` (E5.2, item 5): an edit of the body starts no run by itself, since `.github/workflows/pr-tests.yml` has no `types:` line (`grep -c 'types:' .github/workflows/pr-tests.yml` prints 0). That a re-run keeps the old event payload is GitHub's documented behaviour, not tested here. | lead, operator |
| R-28 | GitHub itself does not refuse a merge when the check is red; only `scripts/merge_pr.sh` reads the result | The repo setting is the operator's (question O-9). | operator |
| R-29 | E6.4 adds one section to the release notes of the closed STC-51 package | It is needed while `docs/stc/current-release.json` names STC-51. It is question O-12. | operator |
| R-30 | The skills and templates are outside the repo | E6.5 prepares the diff. Applying it waits for the operator's yes (question O-13). | operator |
| R-31 | The cloud start (E5.4) needs the lead to start a cloud session, and a cloud session lacks things the host has: the linker, the desktop libraries, Vault, YouTrack, the samples, the global skills | If E5.4 falls at a checkpoint, ruling 4 stays open and the release notes say so (`decisions.md` D-31). | lead |
| R-32 | The third sample of the language count is private and only on this host | E6.1 runs on the host. No record name of that sample enters this repo; the name guard does not know those names, so the card's own reading is the only check. | lead |
| R-33 | An answer of the operator does not come before Sunday | A card that depends on a question works on the pick. The pick is named in the receipt and in the release notes. | operator |
| R-34 | The host runs out of memory under many builds | The door's limit of cargo runs is the control (`grep -n 'MAX_CARGO=' scripts/run_tests.sh`). The lead does not raise it. | lead |
| R-35 | The PR check or the build after the merge is red | A red check is a blocker. The lead reads every failed job by name before it calls a failure environmental. | lead |

## 3. Open questions

The 15 questions for the operator are in `decisions.md`, "Open for the operator", each with at most 3 options and
the lead's pick (`python3 -c "import json;print(len(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['open_for_operator']))"`
prints the count). On YouTrack each is a comment on its card with the tag `needs-todd`. No card waits: each works on
the pick until the answer comes. None is answered at package build.

| # | Question, in short | Pick | Cards | Answer |
|---|---|---|---|---|
| O-1 | How does the long list open on the Spells tab? | one folding section per spell level, all text open, filters on top | E2.3 | open |
| O-2 | What prints for a whole-list caster? | every spell of the class list at castable levels, in the default section | E2.4 | open |
| O-3 | How many boxes beside each printed spell? | the spells per day of that level; one box at level 0 | E2.4 | open |
| O-4 | Does the row of boxes per spell level stay? | it goes for casters who prepare, it stays for casters with spells known | E2.4 | open |
| O-5 | Build the feat that adds spells to the druid list? | next package; the sample's held spells stay visible | E2.3, E2.4 | open |
| O-6 | Where the book's text and PCGen differ (Extra Stamina; the sleuth and the grit or panache feats) | Extra Stamina follows the text; the sleuth feats stay as PCGen has them | E3.1, E3.2 | open |
| O-7 | The gnome's +2 on one Knowledge skill | follow the book, one ruled difference to PCGen | E3.5 | open |
| O-8 | How do the sessions of STC-53 deliver? | code parts by their own pull request, data parts through the join | E5.3 | open |
| O-9 | Should GitHub refuse a merge into `develop` when the check is red? | yes, the operator adds the check as required | E5.3 | open |
| O-10 | Does one session own all shared code? | yes, one owner line | E5.3 | open |
| O-11 | Who picks the one rule-data language? | the operator, from the decision page | E6.2, E6.3 | open |
| O-12 | Which old release notes get the player part? | STC-51 only | E6.4 | open |
| O-13 | May the package change the three skill and template files outside the repo? | yes, after the operator has read the diff | E6.5 | open |
| O-14 | Refresh the graph at the end of this package? | no, by default; the operator may change it | E7.3 | open |
| O-15 | Does a tool card (E4) that has not started move with the planning under ruling 12? | yes; one that runs finishes. It is the lead's widening of the ruling | E4.3 | open |

Questions the authors could not settle, for the lead:

- **Q-A. Where is "early Sunday morning"?** The package reads it as Sunday 2027-01-03 about 11:00 UTC, an estimate
  (`scope-draft.md`, "Time"). If the operator means an earlier hour, C2 and C3 move with it.
- **Q-B. The newest release.** `gh release list --limit 1` printed a `stable` release of the 0.51 line at package
  build, not the alpha the intake names. E7.3 names the alpha that holds each fix; it reads the list again and takes
  the alpha made by the merge of this package, not the first row.
- **Q-C. The number of tracked files moved by the package's own commit.** The decisions and the breakdown say
  254,923 (at `6e652fbbff3`); at `88bceb19d6d` the same command prints 254,951 (`git ls-files | wc -l`). Both are
  right for their commit. E5.1 proves the total with its own `count`, not with either number.

## 4. File-touch partitions

The full table is `epic-breakdown.md`, section 3. Its source is the key `serial_files` of the card plan: 25 files
(`python3 -c "import json;print(len(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['serial_files']))"`).
`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py check` fails when two
cards own one file with no order between them. Two cards never hold a file that is held by turn at the same time.
The architecture pages `desktop-app.md` and `testing.md`, the test inventory and `progress.md` are shared by merge:
cards that write them may run at the same time.

The chains, in landing order:

| Chain | Files | Order | What can go wrong |
|---|---|---|---|
| The hub file | `apps/desktop/src-tauri/src/character_hub.rs` | E1.1, then E3.5 (only if its probe needs the file), then E3.3, then E3.4 | Each card owns named functions only. A fifth card that needs the file asks the lead. E2.1 and E2.2 do not edit it. |
| The form | `apps/desktop/src/characterHub/CreateCharacterForm.tsx`, `createLayout.test.ts` | E1.1, then E1.2, then E2.2, then E3.3, then E3.4 (the form only) | E3.3 may go before E2.2 only while E2.1 is not Done. |
| The sheet file | `apps/desktop/src/characterHub/CharacterSheet.tsx` | E1.2, then E2.3, then E3.3, then E3.4 | E2.3 owns `SpellsTab` only. E3.4 owns the weapon list request only. |
| The converter lane | `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`, `data/sheet_rules/**`, `src/rules_core/sheet_rule.rs` | E2.1, then E3.1, then E3.2 | Each writes the whole rule tree. Two at one time would each overwrite the other's data. |
| The spell model tests | `spellDialogModel.test.ts`, `spellsTabModel.test.ts`, `class_spell_levels.rs` (E2.3: tests only) | E2.1 (the new DTO field), then E2.2 and E2.3 | E2.1 only makes the hand-built DTOs compile. |
| The feat catalog | `apps/desktop/src-tauri/src/feat_catalog.rs`, `featTargetOptions.ts` and its test | E3.3, then E3.4 | The same agent if it is free. |
| The PR check | `.github/workflows/pr-tests.yml`, `scripts/tests/test_pr_tests_workflow.py` | E5.2, then E4.3 | E4.3 goes alone if E5.2 is dropped at a checkpoint. |
| The owner map tool | `scripts/owner_map.py` | E5.1, then E5.2 | |
| Architecture pages | `docs/architecture/desktop-app.md` (E1.2, E2.3, E2.4), `testing.md` (E5.2, E6.4), `getting-started.md` (E4.1, E5.4), `parts.md` (E5.3, E5.4) | `desktop-app.md` and `testing.md` are shared by merge: each card owns its own lines. `getting-started.md` and `parts.md` are held by turn: E5.4 waits for E4.1 and for E5.3 | On a page shared by merge a conflict is solved at the merge by the later card. |
| The test inventory | `docs/testing/test-inventory.tsv` and its rendered page | every card that adds, moves or deletes a test file | The one file that fix cards and planning cards both edit (R-7). |
| The screen-test spec | `apps/desktop/scripts/ui-smoke/spec.json` | E7.1 only | |
| Package files | `decisions.md` (the lead, E6.2), `progress.md` (every card) | one writer at a time for `decisions.md`; `progress.md` is appended at each merge, after a fetch | |

Other partitions:

- **The fix cards and the planning cards meet in no file but the test inventory.** E5.4 also waits for the tool card
  E4.1, for one docs page. The planning writes scripts,
  workflows and docs. That is why it can run beside the fixes, and why it can be dropped as one block.
- **Cross-package:** none. No other package branch is open at package build
  (`git branch -r --list 'origin/tranche-*'` lists only `origin/tranche-52`).
- **Closed packages.** One closed file is edited: the STC-51 release notes, by E6.4 (R-29). The STC-45 and STC-47
  folders are read, not edited.
- **Outside the repo.** The outbox samples folder is read by E2.3 and E2.4, never written. The private pack repo is
  read by E6.1, never written. `~/.claude/skills` is written only after the operator's yes, by the lead (R-30).
- **The write-scope check does not guard this package's own cards.** They are held apart by the table above and by
  each card's list of owned files.

## 5. Does not cover

- The risks are the authors' reading of the plan. No card has run.
- The collisions were found by comparing the owned files of the cards. A card may need a file nobody listed.
- No question was put to the operator at this step; the column "Answer" is empty on purpose.
