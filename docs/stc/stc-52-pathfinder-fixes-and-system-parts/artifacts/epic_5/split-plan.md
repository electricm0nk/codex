# The split plan: how STC-53 runs on several sessions

Made by card E5.3. It decides the points of `decisions.md` D-30. The page a session starts from is
`docs/architecture/parts.md`; this page is for the lead and for the operator. STC-53's own intake and package can
change it.

**Waits for the operator.** Three points are written for the lead's pick and marked **[O-8, pick]**, **[O-9, pick]**
and **[O-10, pick]**. Section 9 says what changes with another answer.

## 1. What the measure says

The map was laid over past work: the commits with no merges, dated 2026-12-01 to 2027-01-02, that changed a file
outside the records. The five lists every session edits are left out, because an opening card takes them away
(section 6). Parts are grouped into the lines of section 2. The command is in section 10, and every
count of commits on this page is from its output:

```text
1047 commits; 695 in one line; 725 when engine and screens are one line
only app-shell or tools: 161 ; touch them: 395
touch the line: [('shell', 395), ('data', 315), ('engine', 310), ('screens', 297), ('import', 175), ('packs', 78), ('other systems', 65), ('parked', 25)]
pairs: [(('engine', 'shell'), 131), (('engine', 'screens'), 128), (('data', 'engine'), 123), (('data', 'shell'), 117), (('screens', 'shell'), 112), (('data', 'screens'), 90), (('engine', 'import'), 55), (('import', 'shell'), 44), (('import', 'screens'), 39), (('packs', 'shell'), 34), (('data', 'import'), 29), (('other systems', 'shell'), 23)]
```

- About two of three commits stay in one line, with nobody trying to. That is enough to start.
- 395 commits touch the shell line, and 234 of those (395 less 161) touch another line too. **The shared code is the
  bottleneck, not the data.** So the shell line starts first, and it answers requests before its own work.
- This counts commits, not conflicts.

## 2. The lines of the first day (D-30 point 1)

Seven lines, one session each. Together they hold every part of the map, so no file is without a writer.

| Line | Parts it holds | Helpers below it |
|---|---|---|
| **Shell** | `app-shell`, `tools` | none: one writer |
| **Data** | `converter`, `pf1e-join`, and it joins `pf1e-book:*` and `parked:*` | one session per book or system, only when there is such work |
| **Engine** | `pf1e-engine` | none on the first day |
| **Screens** | `pf1e-screens`, `pf1e-print` | one for `pf1e-print` when it has its own card |
| **Import** | `pf1e-import` | none |
| **Packs** | `rule-packs`, `campaigns` | one for `campaigns` when it has its own card |
| **Other systems** | `starfinder-1e`, `third-builtin` | one per system |

One **lead** session on the host beside them. It writes no code. It gives out cards, moves them in YouTrack (a cloud
session cannot), gives shared-change requests to their owners, and merges.

- Why `converter` and `pf1e-join` are one line: each converter change rewrites `data/sheet_rules`. Two writers would
  rewrite one tree.
- Why `campaigns` goes with packs: its one known card is "campaigns hold only core characters", which is pack work.
- Why the parked systems get no session on the first day: no engine reads them. Their next step is L-3 (the PCGen game
  modes as bundled packs), which comes after L-2.
- **Where they run.** The shell line and the lead run on the host: the shell line does the screen runs, and the lead
  needs YouTrack. The import line runs on the host too, because the operator's sample characters are only there. The
  other five may run in the cloud, if E5.4 shows that a part builds there. If E5.4 did not run, the first cloud line
  is that proof, and the others wait for its result.
- **Start small.** How many cloud sessions run well at once is not known. Start the seven lines; add helpers on day 2
  after a look at the quota and at the queue of checks.

## 3. Engine and screens: two lines (D-30 point 2)

**Decision: two lines.** 128 commits touched both, which looks like a case for one. But one line for both would have
put only 30 more commits inside one line (725 less 695): nearly all commits that touch both also touch a third line.
One line would lose a whole session to win little.

The rule that makes two lines work:

1. A feature that needs both goes in two pull requests, the engine first. The engine only adds; it removes the old
   function after the screens stopped using it.
2. The two lines agree on the function's name and result type in the card, before either starts.
3. If it cannot be cut so, the lead gives one session both parts for that one card (`Write-scope: pf1e-engine
   pf1e-screens docs/stc/<folder>`), and the other line does not touch those files until it lands.

Look again on day 6: if more than half of the week's cards of the two lines needed rule 3, they become one line.
The "half" is a proposal, not a measured limit.

## 4. How a part asks for a shared change (D-30 point 3)

**[O-10, pick: one owner line for the shell and the tools; the converter with the data line.]**

1. The session writes the request in its receipt, under "Shared changes asked for": file, exact diff, why, what waits.
2. The lead makes a card for the owner line, in the same pass in which it reads the receipt.
3. The owner takes requests before its own cards, and lands each as a small pull request.
4. The asking session goes on with other work and merges `develop` when the change is in.

Nobody changes a shared file alone, not one line. A request the owner refuses goes to the lead with the reason.

**The limit to watch:** a request that is not in `develop` on the next day. If that happens on two days, the lead moves
one shell card to another line by changing the map (a pull request of the shell line), not by an exception.

## 5. How work comes together (D-30 point 4)

**[O-8, pick: code parts by their own pull request, data parts through the join.]** This replaces "one pull request per
package" (STC-50 retrospective, section 8) for STC-53 only. The reason of that lesson was the cost of the check, and
it stays true: a check of a code change took from 48 minutes to 2 hours 48 minutes in five green runs
(`gh run list --workflow pr-tests.yml --limit 12 --json databaseId,conclusion,startedAt,updatedAt,headBranch`, runs
52883335422, 52044111144, 52028097327, 51979227551, 51844565545). So:

- A line opens at most one pull request a day, with the day's finished cards in it. The shell line may open more,
  because the others wait for it.
- A branch is merged or brought up to `develop` at least every second day.
- Book and parked sessions push a branch and open no pull request. The data line joins what is green once a day at
  most, and runs the generators once per join.
- The lead merges, in this order: shell, data, engine, then the rest. After each merge the open branches merge
  `develop`.
- A merge into `develop` also starts a build (`publish-tester-release.yml`), about an hour in the last runs. The lead
  watches it: two green pull requests can still break each other, and this build is where that shows.

**[O-9, pick: GitHub refuses a red merge.]** The operator adds the check "Test (PR into develop)" as required, in the
repo's settings, rule set of `develop`. Two notes for that click:

- That check always runs, also on a docs change, so it cannot hang a pull request.
- Leave "Require branches to be up to date before merging" **off**. With it on, each merge sends every other open pull
  request through the whole check again.

Until the click is made, `scripts/merge_pr.sh` is the only guard, and nobody merges without it.

**One file nobody shares.** In STC-52 every card appends to one `progress.md`. With seven lines that file conflicts at
each merge. In STC-53 each line writes `artifacts/<line>/progress.md` in the package folder, and only the lead writes
the package's `progress.md`.

## 6. The opening cards (before the lines write code)

All three are in `later_package` of the card plan. Cards 1 and 2 must be in `develop` before any other line pushes
code. Until then the other lines read, write their failing tests, and agree on names (section 3, rule 2).

| # | Card | Line | Done when |
|---|---|---|---|
| 1 | **The lists every session edits**: the test inventory, the slow-test list, the screen-test list | Shell | In a throwaway clone, two branches that each add a test and a screen-test row merge with no conflict, and `test_inventory.py check` passes. The pages that are made from the lists are no longer tracked. **A part can add its own row without leaving its part**: the rows are one file per part, and the map gives that file to the part |
| 2 | **The test module of `character_hub.rs`** moves to a file of its own. A move only | Screens | The list of test names (`cargo test ... -- --list`) is the same before and after. The module starts at the line `grep -n '^mod tests' apps/desktop/src-tauri/src/character_hub.rs` prints, in a file of 29,165 lines (`wc -l apps/desktop/src-tauri/src/character_hub.rs`) |
| 3 | **One script that runs the join order** of a book batch | Data | The script runs the steps of `docs/stc/stc-50-remaining-pf-books-in-lanes/workflow-instruction.md`, section 5, in order, stops at the first failure, and changes nothing when it runs on a tree that is joined already |

- The last sentence of card 1 is new and matters most. Today a new test file needs a row in
  `docs/testing/test-inventory.tsv` in the same commit, and that file is in `tools`. So every honest session that adds
  a test file fails the write-scope check. If card 1 is late, the lines cannot start.
- Card 1 splits in two if it takes long: first the test inventory and the slow-test list, then the screen-test list.
- Card 3 holds nobody up. It is needed only when new books join. If no book work is planned, it waits.
- Before card 1, the shell line sets the version line of the package, once.

## 7. The folder move against the map (D-30 point 5)

The move (L-2 of `docs/stc/stc-46-rule-packs/forward-scope-register.md`) puts each system's data in one folder.

**Decision: the map first, the move later, and not inside a run.**

- The move is not needed for parallel work. The map already separates the systems by glob.
- It touches 146,796 files (`git ls-files data/corpus data/sheet_rules | wc -l`). Every open data branch would
  conflict with it.
- STC-46 puts L-1 (packs on packs) before L-2. E6.3 places L-1 to L-4; this page only says when the move can happen.
- **When:** on a closing day, when every branch is merged and no session runs; at the earliest the closing day of the
  first run, and only if L-1 is in. Otherwise the next one.
- **How:** one pull request, by the data line, with the line `Write-scope: lead folder move`. The map's globs change in
  the same commit. `owner_map.py validate` fails on a glob that matches nothing, so a forgotten rule shows at once. No
  other change goes in it.

## 8. The 6-day run and the closing day (D-30 point 6)

The dates are those of the first run, if STC-52 closes on Sunday 2027-01-03 as planned.

| Day | What happens |
|---|---|
| Sunday 01-03 (closing day of STC-52) | The operator tests the alpha, does the intake of STC-53 and says go. The lead builds the package. Opening cards 1 and 2 start as soon as he says go |
| Day 1, Monday 01-04 | Opening cards land. Then the seven lines start. Each line's first card is small, so that the way from card to merge is proven once per line |
| Days 2 to 4 | The main work. Helpers are added where a line has a queue. The lead writes the day's state once a day: merged, waiting, blocked, questions |
| Day 5, Friday 01-08 | The last day a card may start, and only one that can end on the same day |
| Day 6, Saturday 01-09 | No new card. By noon UTC the last pull request of each line is open; by the evening all are merged or named as open. Then: the screen tests once, release notes, branch sweep, the build is green, the page for the operator |
| Day 7, Sunday 01-10 | The operator's day |

**If the run breaks off** (quota, an outage): each line has pushed, each card is small, and `develop` is green after
each merge. The lead goes straight to the day 6 steps with what is merged.

**No question stops the run.** The operator is at work. A question gets at most 3 options and a pick, the card works on
the pick, and the question waits for day 7. Only a card that cannot go on without him stops, and the others go on.

### What each line delivers by day 6

A proposal for the intake of STC-53. It gives a place to each row of `later_package`
(`python3 -c "import json;[print(i,x['what']) for i,x in enumerate(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['later_package'],1)]"`;
the numbers in brackets are its output). No size was measured. "Then" is work that follows if the first part is in.

| Line | In `develop` by day 6 | Then |
|---|---|---|
| **Shell** | The lists (11). The frame for pack sameness level 2: one save store and one set of commands, with old saves still loading (1). Every request of the other lines | The shell self-tests in the check (25); the door leases a test machine (34) |
| **Data** | The join script (14), if books are planned. `.MOD` class features (8). The gates that were counted and not read (24) | More class kinds (9); the open join and converter cards of STC-50 (10) |
| **Engine** | Its half of the engine split, by the design of E6.3 (3). A feat that adds spells to a class list (17) | Domain spells, spirit magic and archetype changes of a class list (20) |
| **Screens** | The test module move (12), then the commands of `character_hub.rs` by topic (13). "Add Spell" goes to the right class (18); create counts the spells (19) | The one build screen and sheet view for core and packs, level 3 (2); a book filter for spells (21); four weapon lists (22); the default gnome trait's +2 on a Craft or Profession, whose reading of the import file is the import line's half (23); the slow sync commands (6) |
| **Import** | The committed characters exported again with the new keys (7) | Differences the operator finds in his own characters |
| **Packs** | The changes of the pack language, after the pick of O-11 (28). Campaigns hold pack characters (4), when level 2 is in | A portrait for a pack character (5); packs on packs, L-1 (30); the second pack on the pack path, L-4 (33) |
| **Other systems** | Create opens the sheet, for both systems (16) | Their step to packs, if E6.3 says that they count as packs |

Not in the first run: the root slow tier as two jobs (15), PCGen data of the parked systems in the pinned fetch (26),
one change list from all release notes (27), the private-deal books (29), the folder move with L-2 (31, section 7),
the game modes as packs, L-3 (32).

**The order that matters.** Rows 1, 2, 3, 4 and 28 are one piece of work in four lines. E6.3 designs it and sets its
order; where it differs from this table, E6.3 is right. The default until then: the shell line lands the common save
and result types by day 3, and the other three lines build on them. If they are not in `develop` by the end of day 3,
level 3 (2) and campaigns (4) leave the run, and the lines take the next row of their own.

### What the lead has ready on the evening of day 6

One page for the operator, in the package folder:

1. What a player can see that is new, by line, with the alpha's number.
2. What is open, and why.
3. The questions, each with at most 3 options, the pick, and what was built on the pick.
4. A proposal for the next run: the lines, and a first card for each.

### What the operator does on day 7

1. Reads the page.
2. Tests the alpha, and names each problem.
3. Answers the questions.
4. Promotes to beta and stable, if he wants to.
5. Does the intake of the next run: confirms or changes the lines and the cards, and says go.

The lead builds the next package between steps 4 and 5 and after the go. The folder move, if its time has come, runs
on this day before the next go.

## 9. If the operator answers otherwise

| Question | Pick | With another answer |
|---|---|---|
| O-8, how sessions deliver | (c) code by its own pull request, data through the join | (a) each session its own: book sessions also open pull requests, and the join runs after each; expect one join at a time. (b) one join session, one pull request a day: section 5 loses the merge order, the lead joins all branches daily, and one red line holds up all. In both cases "How work comes together" in `docs/architecture/parts.md` changes |
| O-9, GitHub refuses a red merge | (a) yes | (b) no: `merge_pr.sh` stays the only guard. Nothing else changes |
| O-10, one owner for shared code | (a) yes | (b) each part changes shared code in a small separate pull request with that shared part in its `Write-scope` line. Section 4 and "Shared files" in `docs/architecture/parts.md` change. The lead then lets only one such pull request be open per shared file |

## 10. The command of section 1

From the repo root. It reads the map in the tree, so the figures move when the map changes; the commits are fixed by
the commit id and the two dates.

```bash
python3 - <<'PY'
import subprocess, sys
from collections import Counter
from itertools import combinations
sys.path.insert(0, "scripts")
import owner_map as o
m = o.OwnerMap(open(o.MAP_FILE).read())
LISTS = {"docs/testing/test-inventory.md", "docs/testing/test-inventory.tsv", "scripts/slow-tier.tsv",
         "apps/desktop/scripts/ui-smoke/spec.json", "docs/testing/ui-smoke-inventory.md"}
LINE = {"pf1e-join": "data", "converter": "data", "pf1e-book": "data", "pf1e-engine": "engine",
        "pf1e-screens": "screens", "pf1e-print": "screens", "pf1e-import": "import", "rule-packs": "packs",
        "campaigns": "packs", "app-shell": "shell", "tools": "shell", "starfinder-1e": "other systems",
        "third-builtin": "other systems", "parked": "parked"}
out = subprocess.run(["git", "log", "520d2e39866", "--no-merges", "--since=2026-12-01T00:00:00Z",
                      "--until=2027-01-02T00:00:00Z", "--no-renames", "--name-only", "--format=%x01%h"],
                     capture_output=True, text=True, check=True).stdout
commits = []
for block in out.split("\x01")[1:]:
    parts = {m.place(f)[0].split(":")[0] for f in block.splitlines()[1:] if f and f not in LISTS} - {"records"}
    if parts:
        commits.append({LINE[p] for p in parts})
one = [{"engine+screens" if x in ("engine", "screens") else x for x in c} for c in commits]
print(len(commits), "commits;", sum(len(c) == 1 for c in commits), "in one line;", sum(len(c) == 1 for c in one),
      "when engine and screens are one line")
print("only app-shell or tools:", sum(c == {"shell"} for c in commits), "; touch them:", sum("shell" in c for c in commits))
print("touch the line:", Counter(x for c in commits for x in c).most_common())
print("pairs:", Counter(p for c in commits for p in combinations(sorted(c), 2)).most_common(12))
PY
```

## 11. Does not cover

- No run was tried with this split. The replay counts where past commits landed; the sessions that made them did not
  try to stay in a part.
- The sizes of the cards are not measured. The day 6 table is what should fit, not what was shown to fit.
- Whether GitHub runs seven checks at once, and how much quota seven sessions use, is not known.
- That a part builds alone in the cloud is E5.4's proof, not this page's.
- Work that no row names, for example what the operator finds in the STC-52 alpha, has no line yet. It goes to the line
  whose part holds the file (`owner_map.py place`).
