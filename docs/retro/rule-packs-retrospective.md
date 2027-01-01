# Rule packs retrospective — STC-46 (tranche-46)

**Package:** `docs/stc/stc-46-rule-packs/`. **Branch:** `tranche-46`, first commit `d26fa379aa` (2026-12-06).
**Written:** 2026-12-09 by card E7.1, from `docs/retro/events/stc46-*.jsonl`, the board, the receipts and git.
**State when written:** 69 of 73 cards complete with this card; E7.2 to E7.5 are open (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ && $5 ~ /^ complete *$/' docs/stc/stc-46-rule-packs/kanban.md | awk 'END{print NR}'`). The PR, the merge and the publish are E7.5's and are not in this page.

Every figure below carries its command. A figure with no command is marked an estimate.

## 0. How to re-derive the figures

```bash
python3 scripts/retro.py summary --since 2026-12-06 --json      # the whole log since the launch day, every package
# this package only (its cards and its lead write files named stc46-*):
python3 - <<'PY'
import json, glob, collections
ev = [json.loads(l) for f in sorted(glob.glob('docs/retro/events/stc46-*.jsonl')) for l in open(f)]
print(len(ev), collections.Counter(e['type'] for e in ev))
inc = [e for e in ev if e['type'] == 'incident']
print(collections.Counter(e.get('recurrence_key') for e in inc).most_common())
PY
```

The selector is the file name, not a date: STC-45 closed and STC-47 ran on the same days, and a date range takes
their events too. A run on a test guest writes its `verification` event on the guest, not here: the count of
verify runs below is of runs on this box only.

## 1. Raw tally

| Figure | Value | Command |
|---|---|---|
| Event files of this package | 56 | `ls docs/retro/events/stc46-*.jsonl \| awk 'END{print NR}'` |
| Events | 213 | the Python of section 0, first line |
| By type | verification 109, incident 65, correction 33, rework 5, resolution 1 | the same |
| Incident keys | 38 different keys for 65 incidents | the Python of section 0, second line |
| Corrections by who was wrong | package docs 14, a card's receipt or claim 9, the lead's RED or dispatch note 9, other 1 (of 33) | a keyword sort of the `subject` field; an **estimate**: the field is free text |
| Cards | 73 on the board; 51 at authoring; 22 found in flight | `acceptance-and-verification.md` G-CL |
| Commits on the branch | 212 at `948f344a51` | `git rev-list --count d26fa379aa..origin/tranche-46` |
| Days | 4 (2026-12-06 to 2026-12-09); events per day 58, 119, 2, 31, 3 (UTC dates; the last is the evening of 2026-12-09 here) | the `ts` field, first 10 characters |
| Code and scripts changed | 100 files, 13,931 lines added | `git diff --shortstat d26fa379aa~1 origin/tranche-46 -- crates apps src scripts .github` at `49c8fe76ec` |
| `retro.py validate` | 100 problems in 5,800 events of the whole log; none looked at here | `python3 scripts/retro.py validate` |

Incidents by family (keys joined by their first words; the keys are in the command of section 0):

| Family | Firings | What it is |
|---|---|---|
| `fence-exit*` | 17 (5 keys) | a card wrote a file that was not on its closure list |
| `files-you-own*` | 9 (6 keys) | the listing script crashed, was late, missed a file or copied a guarded path |
| `cargo-*` | 8 (6 keys) | more than 3 cargo processes, or a build folder not set |
| `discovery-noted-without-a-card` | 5 | a gap written down with no card |
| `ui-smoke-*` | 5 (3 keys) | the screen test did not start on a cold build or a guest |
| the test door | 4 (2 keys) | a test run outside the door (3); two runs' output crossed (1) |
| disk | 3 (2 keys) | the box or a guest ran full |
| `frontend-test-unsettled-top-level-await` | 2 | see item 7 of section 2 |
| 12 other keys | 12 | one firing each |

## 2. What the data says

1. **The largest incident family is the control this package built to stop it.** `fence-exit` and the listing
   script together are 26 of the 65 incidents. The closure list is a whole-word text search. It lists a
   file that mentions `progress` and misses a test file that does not exist yet. It took three cards to make
   the return check pass correct work: E0.7 built it, E0.10 made it list a named path, E7.1 made it read the
   listing script's own redaction line. Each time agents had worked round the refusal first.
2. **The cargo limit needed three steps: a warning, a function, a count at every start.** The family fired
   8 times under 6 keys. E0.8 turned the warning into a shell function. The function did not hold
   for a verify run: the door counted a run once, and each later cargo stage started with no count. E7.1 saw 4
   cargo processes during the release check and built the count at every start, under a lock.
3. **Split keys hid the recurrence.** E3.MC found 5 cargo-limit incidents under 4 keys; the summary showed no
   key above 2. A recurrence that the summary cannot show is not acted on.
4. **Our own prose is still the artifact most often wrong.** Of 33 corrections, 14 are of package docs, 9 of the lead's own RED or dispatch note and 9 of a card's receipt (section 1; an estimate by keyword). Six of the lead's nine are a cheap RED (`grep -q` on a folder) that an earlier card had already turned green or changed the exit code of.
5. **A gap written under "Does not cover" with no card was the usual way work slipped.** The key
   `discovery-noted-without-a-card` fired 5 times, at 4 merge checks. Three cards wrote "needs no card" for the
   same hole (no screen prints a pack character); the merge check did not agree, and E6.7 and E6.8 closed it.
6. **A third of the cards were found in flight.** 22 of 73 cards were not in the package at authoring
   (`acceptance-and-verification.md` G-CL: 51 at authoring). The closure card found two more pieces of work
   (the count at every cargo start; the redaction line) and did them under three lead rulings.
7. **One flaky test had a cause.** `frontend-test-unsettled-top-level-await` fired once in a full verify and was green twice after. Under load (12 loops at once) it came back 1 time in 300
   runs of one test file, with exit code 13. The cause was the
   editor dependency's `node` entry files, each a top-level `await import(...)`. The test runner now resolves
   with the `development` condition, as the app's bundler does: 600 of 600 runs clean.

## 3. What worked

- **The lead's return check.** It refuses a returned card by rule, not by reading. It found the gaps that
  became E2.11 and E3.7, and it kept 4 receipts open until they were true.
- **Merge checks that disagree.** E6.MC read "needs no card" three times and added two cards instead.
- **The name guard with hashed words, and the push hook.** 0 hits in the 191 commits of the two scanned ranges (`acceptance-and-verification.md` G-K, run at `948f344a51`).
- **The RED in the dispatch log.** 9 of the 33 corrections are of the lead's own RED or note, caught by the
  card before it wrote code (section 1).
- **Test guests through one door.** The full verify ran on a guest each time it was asked for; the box kept
  its three cargo slots for building.
- **Asking the lead inside the turn.** Three rulings came back by commit in minutes (`progress.md`, Run D,
  lead rulings 1 to 3). None needed the operator.

## 4. What did not work

- **The closure list is noisy.** E7.1's list has 4,677 lines; one symbol (`verify`) took 3 minutes to list. A
  list that long is not read, so it fences nothing a person checks.
- **"Needs no card" was an exit.** The check accepts any reason after those words.
- **Gate text went stale and nothing tested it.** G-1 names two UI smoke rows that do not exist by those ids
  (the file row is `settings-tab-packs-add-example-pack-from-file`; the GitHub add has no smoke row, E5.8
  proved it on the real screen with a key). G-7 names `v0.2.0`; the release is `v0.2.1`. G-K's third range
  holds 0 commits since Run 0 merged into `develop`.
- **A full verify is about 2 h on a guest.** The door run of the full verify, the goldens and the pack tests on guest test-01 took 1 h 59 min (14:42 to 16:41, `artifacts/epic_7/e7.1/full_verify_stages.txt`). The release check on this box took 4 h 16 min (16:43 to 20:59), 53 of 53 stages; one stage alone, the class census, took about 53 min in a debug build. A card that changes a script pays this twice.
- **The limit of 3 cargo processes is shared with another live package.** A start now waits for a slot. That
  is the rule; it also means a release check behind three busy lanes is slow, and a stage can end as a slot
  wait that ran out.
- **Test runs outside the door.** 3 firings, the last by E7.1 itself (frontend runs for the flaky-test search).
- **`CARGO_SLOT_HELD` was a trust mark.** Any process could set it and skip the count. It is gone.

## 5. Changes for the next bundle

1. **Key names come from a list.** A card picks its recurrence key from the keys already in the log
   (`python3 scripts/retro.py summary`), and adds a new one only when none fits.
2. **A "needs no card" reason carries a command.** The return check should refuse the words with no command
   after them.
3. **The closure list takes paths first.** A card names the files it will write; the symbol search is the
   second step, for callers. A new test file is named before it is written.
4. **Gate text is tested.** A gate that names a smoke row, a release tag or a commit range gets a check that
   the thing exists, in the package's own launch gate.
5. **Verify events from a guest come home.** The door should copy the guest's `verification` event into the
   caller's log, so the count of runs has its real denominator.
6. **The dispatch prefix follows the scripts.** `workflow-instruction.md §2.1` still says a door run is "not
   held twice"; after E7.1 every cargo start is counted. The next package copies the prefix from the scripts'
   own header, not from the last package.
7. **Plan the closure card as work, not as a scan.** Class R was never measured; this one ran more than 8 hours of wall time (an **estimate**: its first retro event is at 18:33 UTC and this page was written after 02:00 UTC), most of it two verify runs and waits for a cargo slot.

## 6. Not covered

- **Cost in tokens and money.** Nothing in the log records it.
- **Verify runs on guests.** Their `verification` events stay on the guest; the 109 here are runs on this box.
- **The corrections table is a keyword sort.** The `subject` field is free text; the split is an estimate.
- **Events with a wrong actor.** Only files named `stc46-*` were read. An event a card wrote under another
  name is not counted.
- **E7.2 to E7.5.** The docs pass, the graph, the release notes, the PR, the merge and the publish come after
  this page. A problem found there is not in it.
- **Pack A's own repo.** Its branch for this package is not merged into its default branch (2 commits ahead);
  its release `v0.2.1` exists and passes the checker. No retro log is kept there.
- **Why the flaky frontend test fires only under load.** The cause is named and removed; the exact race inside
  node between the entry file's `await` and the process end was not traced.
