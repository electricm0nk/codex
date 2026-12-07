# STC-46 run plan (E0.P, 2026-12-06)

Per run: its cards, its lanes, and a time projection built from the measured timings of Run 0
(`E0.3_cycle_receipt.md`, `E0.MC_cycle_receipt.md`). Every projected figure is an **estimate**; every input it is
built from is a measured figure with the command that produced it. The last MC of each run re-measures and rewrites
the next run's projection here (`workflow-instruction.md §10` step 5). A projection past 7 days, or a population
that grows past 1.5 times a figure here, stops dispatch (`§12.2`).

## 1. Measured inputs

| Input | Value | Command | Scope |
|---|---|---|---|
| Full verify | 6,255 s | the door's result files: `python3 -c "import json,glob; [print(f, json.load(open(f))['seconds'], json.load(open(f))['command']) for f in sorted(glob.glob('$HOME/.local/state/codex-run-tests/results/20261206*.json'))]"` | one run, guest test-01, `f013df22ca` |
| Quick verify | 1,545 s and 1,437 s | the same command | two runs, guest test-01 |
| `packs-full` | 4 s and 9 s | the same command | two runs, guest test-01 |
| `cargo test --locked -p codex-pack` | 4 – 5 s | the same command | four runs, guest test-01 |
| Print goldens | 32 s + 72 s | the same command | one run each, guest test-01 |
| `npm ci` + `npm test` (two files) | 80 s | the same command | one run, guest test-01 |
| UI smoke run (`node scripts/ui-smoke/run.mjs`) | 182 – 2,568 s | the same command, the 2026-12-06 `ui-smoke` rows (STC-45's E7.1 and E8.MC) | 11 runs, local |
| PR check (`pr-tests.yml`) on `tranche-46` | 4,408 s | `gh run list --workflow pr-tests.yml -L 4 --json databaseId,headBranch,conclusion,createdAt,updatedAt` (run 47686039024, `updatedAt - createdAt`) | one green run (the Run 0 PR) |
| `develop` publish (`publish-tester-release.yml`) | 3,475 – 4,399 s | `gh run list --workflow publish-tester-release.yml -L 4 --json databaseId,conclusion,createdAt,updatedAt` | three green runs |
| Card wall clock, no long gate | 3 – 9 min (E0.2 3, C1 4, E2.1 9, E0.1 9) | `git log --format='%h %cI %s' c3535dcefa^..c9f2714165` (minutes between a card's commit and the commit before it in its lane) | 4 cards; an **estimate**: commit times, not start times |
| Card wall clock, with a quick verify | 33 min (E0.4, E0.MC, E0.5) | the same `git log` | 3 cards; estimate as above |
| Card wall clock, with the full verify | 109 min (E0.3) | the same `git log` | 1 card; estimate as above |
| Run 0, whole | 188 min (`c3535dcefa` 09:29 to `1d418a5b46` 12:37) | the same `git log` | 7 cards; the operator ruling and the PR after it are not counted |

Not measured in this package (0 runs): `verify.sh --release`; `graphify` on the final tree; a `formula-sheet`
crate test (the crate does not exist yet: `ls crates` prints `codex-ingest`, `codex-pack`); the desktop cargo
suite on its own (it ran only inside the full verify).

## 2. Card classes (minutes, low and high)

| Class | Low | High |
|---|---|---|
| W: work card; its own targeted tests; low = E2.1's 9 min, high = a card that also runs the quick verify (33 min, rounded up); high raised to 38 at the Run A close (section 8), to 65 at the Run B close (E5.4, section 9) | 9 | 65 |
| S: screen card; W plus one UI smoke run (182 – 2,568 s) | 12 | 78 |
| P: print card; W plus the print goldens (104 s) | 11 | 37 |
| M: merge check; low = E0.MC with a quick verify (33 min), high = the full verify (6,255 s) plus 9 min; high raised to 130 at the Run A close (E2.MC, section 8), to 184 at the Run B close (E5.MC, section 9) | 33 | 184 |
| R: final scan with `verify.sh --release`; not measured: low = the full verify plus 9 min, high = twice that | 113 | 226 |
| X: PR, merge and publish watch; W plus the PR check (4,408 s) plus the publish (3,475 – 4,399 s) | 140 | 182 |

## 3. Cards, runs, lanes, classes

Every card on the board is in exactly one run (the `Run` column of `kanban.md`; this table must agree with it,
the projection command below asserts that).

| Card | Run | Class | Lane | Status at this plan |
|---|---|---|---|---|
| C0 | 0 | W | main | complete |
| C1 | 0 | W | main | complete |
| E0.1 | 0 | W | main | complete |
| E2.1 | 0 | W | checker | complete |
| E0.4 | 0 | W | main | complete |
| E0.3 | 0 | M | main | complete |
| E0.MC | 0 | M | main | complete |
| E0.2 | A | W | rules | complete |
| E0.5 | A | W | main | complete |
| E0.P | A | W | main | this card |
| E0.6 | A | W | main | added by E1.MC after this plan; complete |
| E1.1 | A | W | rules | todo |
| E1.2 | A | W | rules | todo |
| E1.3 | A | W | rules | todo |
| E1.4 | A | W | rules | todo |
| E1.5 | A | W | rules | todo |
| E1.6 | A | W | rules | todo |
| E1.7 | A | W | rules | todo |
| E1.MC | A | M | rules | todo |
| E2.2 | A | W | checker | todo |
| E2.3 | A | W | checker | todo |
| E2.4 | A | W | checker | todo |
| E2.5 | A | W | checker | todo |
| E2.6 | A | W | checker | todo |
| E2.7 | A | W | checker | added by E1.MC after this plan; complete |
| E2.MC | A | M | checker | todo; closes Run A |
| E3.1 | B | W | engine | todo |
| E3.2 | B | W | engine | todo |
| E3.3 | B | W | engine | todo |
| E3.4 | B | W | engine | todo |
| E3.5 | B | W | engine | todo |
| E3.MC | B | M | engine | todo |
| E4.1 | B | W | packa | todo; **held by Q-1 and Q-2** |
| E4.2 | B | W | packa | todo; waits on E4.1 |
| E4.3 | B | W | packa | todo; waits on E4.1 |
| E4.MC | B | M | packa | todo; waits on E4.1 |
| E5.1 | B | W | import | todo |
| E5.2 | B | W | import | todo |
| E5.3 | B | W | import | todo |
| E5.4 | B | W | import | todo |
| E5.5 | B | S | import | todo |
| E5.6 | B | S | import | todo |
| E5.MC | B | M | import | todo |
| E6.1 | C | W | character | todo |
| E6.2 | C | S | character | todo |
| E6.3 | C | S | character | todo |
| E6.4 | C | P | character | todo |
| E6.5 | C | W | character | todo; **held by Q-1 and Q-2** (needs E4.MC and the Pack A key) |
| E6.MC | C | M | character | todo; waits on E6.5 |
| E7.1 | D | R | main | todo |
| E7.2 | D | W | main | todo |
| E7.3 | D | W | main | todo |
| E7.4 | D | W | main | todo |
| E7.5 | D | X | main | todo |
| E2.8 | B | W | checker | complete; found by E3.1 in Run B |
| E2.9 | B | W | checker | complete; found by E4.1 in Run B |
| E0.7 | C | W | main | todo; found by E4.MC |
| E0.8 | C | W | main | todo; found by E3.MC |
| E0.9 | C | W | main | todo; found by E3.MC |
| E2.10 | C | W | checker | todo; found by E3.MC |
| E3.6 | C | W | engine | todo; found by E3.MC |
| E4.4 | C | W | packa | todo; found by E4.MC |
| E5.7 | C | M | import | todo; found by E5.MC; holds `gate`; class M is a bracket for a wait on a CI run on two more systems, an **estimate** |
| E5.8 | C | S | import | todo; found by E5.MC |
| E5.9 | C | W | import | todo; found by E5.MC; holds `landing` |
| E5.10 | C | S | import | todo; found by E5.MC |

## 4. Projection per run

Model: a card starts when every `Depends on` card has finished and its lane's previous card has finished; one
writer per lane, lanes in parallel; a run starts when the run before it closes. A `complete` card costs 0. The
3-cargo-slot limit is not modelled: in Run B the three MCs (E3.MC, E5.MC `all`; E4.MC 1) can collide, which adds up
to one M (33 – 113 min) to Run B. Agent queueing and the lead's time between runs are not modelled.

Command (from the repo root; prints the figures below):

```bash
python3 - docs/stc/stc-46-rule-packs/kanban.md docs/stc/stc-46-rule-packs/artifacts/epic_0/run-plan.md <<'EOF'
import re,sys
kan,plan=sys.argv[1],sys.argv[2]
cards=[]
for l in open(kan):
    f=[x.strip() for x in l.split('|')]
    if len(f)>10 and re.match(r'^(C|E)\d',f[1]):
        cards.append(dict(id=f[1],st=f[4],dep=[] if f[5] in('—','') else [d.strip() for d in f[5].split(',')],lane=f[6],run=f[9]))
band={}
for l in open(plan):
    m=re.match(r'^\| ([A-Z]):[^|]*\| (\d+) \| (\d+) \|',l)
    if m: band[m.group(1)]=(int(m.group(2)),int(m.group(3)))
cls={}
for l in open(plan):
    m=re.match(r'^\| (C\d|E\d\.[0-9A-Z]+) \| (\w) \| ([A-Z]) \|',l)
    if m: cls[m.group(1)]=(m.group(2),m.group(3))
ids=[c['id'] for c in cards]
assert sorted(ids)==sorted(cls), ('plan/kanban card sets differ', set(ids)^set(cls))
for c in cards: assert cls[c['id']][0]==c['run'], ('run differs',c['id'])
for k in (0,1):
    t0=0;fin={};print(['low','high'][k])
    for run in '0ABCD':
        lanefree={};end=t0
        rc=[c for c in cards if c['run']==run];done=set();order=[]
        while len(order)<len(rc):  # kanban order, but a card waits for a same-run dependency listed below it
            c=next(c for c in rc if c['id'] not in done and all(d in fin or d in done or d not in ids or all(x['id']!=d for x in rc) for d in c['dep']))
            done.add(c['id']);order.append(c)
        for c in order:
            s=max([t0,lanefree.get(c['lane'],t0)]+[fin.get(d,0) for d in c['dep']])
            d=0 if c['st']=='complete' else band[cls[c['id']][1]][k]
            fin[c['id']]=s+d;done.add(c['id']);lanefree[c['lane']]=s+d;end=max(end,s+d)
        print(f'  Run {run}: {len(rc)} cards, {sum(c["st"]!="complete" for c in rc)} not complete, {end-t0} min ({(end-t0)/60:.1f} h)')
        t0=end
    print(f'  A..D total {t0} min ({t0/60:.1f} h, {t0/1440:.2f} days)')
EOF
```

Output at this plan's commit (E0.P counted `complete`), an **estimate** built from section 1:

| Run | Cards | Not complete | Lanes | Low | High | Closed by |
|---|---|---|---|---|---|---|
| 0 | 7 | 0 | main, checker | 0 min (0.0 h) | 0 min (0.0 h) | E0.MC (closed; measured 188 min, section 1) |
| A | 17 | 14 | main, rules, checker | 129 min (2.1 h) | 471 min (7.8 h) | E2.MC |
| B | 17 | 17 | engine, packa, import | 93 min (1.6 h) | 409 min (6.8 h) | E3.MC + E4.MC + E5.MC |
| C | 6 | 6 | character | 86 min (1.4 h) | 376 min (6.3 h) | E6.MC |
| D | 5 | 5 | main | 280 min (4.7 h) | 513 min (8.6 h) | E7.5 |
| A – D | 45 | 42 | | 588 min (9.8 h) | 1769 min (29.5 h; 1.23 days) | |

Cards per run: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {r=$10; gsub(/ /,"",r); n[r]++} END{for (k in n) print k,n[k]}' docs/stc/stc-46-rule-packs/kanban.md`.
Long path of Run A: E0.5/E0.P (done) → E1.1 … E1.7 → E1.MC → E2.MC (the `rules` lane is serial; the `checker` lane
finishes beside it). Run B is the `import` lane (7 cards, two screen cards). Run C is the one `character` lane.

## 5. The holds (Q-1, Q-2)

Q-1 (the Pack A write grant, D-4) and Q-2 (`PACK_A_REPO`, `PACK_A_TOKEN`) are not given
(`risks-and-open-questions.md §2`; `progress.md ## Operator questions`). They hold **E4.1** and **E6.5**, and with
them every card that waits on those two: E4.2, E4.3, E4.MC (so Run B cannot close), E6.MC (so Run C cannot close),
and all of Run D. The figures above are **work time after the grant**: Run B and Run C end at the later of the
projection and the grant time plus the E4 chain (E4.1 – E4.MC: 4 cards, 60 – 218 min by the classes above) or the
E6.5 – E6.MC tail (42 – 148 min). What can run before the grant: all of Run A; in Run B, lanes `engine` (E3) and
`import` (E5); in Run C, E6.1 – E6.4 (they need E3.MC and E5.MC, not E4.MC). Under `AGENTS.md`'s blocker rule
these two cards return `blocked-escalated` naming the grant if dispatched before it; the dispatch script already
skips them, since their `Depends on` (E2.MC; E6.2, E6.4, E4.MC) will not all be `complete`.

## 6. Against the 7-day rule

Total for Runs A – D: 588 – 1769 min (9.8 – 29.5 h; high 1.23 days), the last line of each block of the command: under 7 days (`§12.2`). The holds
are not work time: a grant that comes later than 7 days after the launch (2026-12-06) is a 7-day stop by itself.

## 7. What this plan does not cover

- Every input but the CI ones is one guest (test-01) and one day; no repeat for spread beyond the counts shown.
- The card wall clocks are commit-time gaps on 8 Run 0 / Run A cards, not measured start-to-finish; Run B – D
  cards (screens, a new crate, the Pack A repo, a saved shape) are larger kinds than any card measured: 0 of 42
  not-complete cards have a measured twin of their own kind beyond W and M.
- Class R (the release check) and the graphify run are not measured; R is a guess bracketed by the full verify.
- The cargo-slot limit and the lead's time between runs are not in the model (section 4).

## 8. Run A report and the re-measured projection (the lead, 2026-12-06, at the Run A close)

Written by the lead after E2.MC returned `complete` (`artifacts/epic_2/E2.MC_cycle_receipt.md`, `d3016afe29`);
E2.MC was told not to edit this file (`progress.md ## Run handle`, run `rA3`).

### 8.1 Run A report

| Figure | Value | Command |
|---|---|---|
| Run A cards complete | 19 of 19 | `awk -F'\|' '$10 ~ /^ A *$/ {n++; if ($5 ~ /^ complete *$/) c++} END{print c" of "n}' docs/stc/stc-46-rule-packs/kanban.md` |
| Board | 54 cards: 26 complete, 28 todo | `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/ {n++; s[$5]++} END{print n; for (k in s) print k, s[k]}' docs/stc/stc-46-rule-packs/kanban.md` |
| Run A wall clock | 529 min (8.8 h), `ca9ce1e342` 14:49 to `d3016afe29` 23:38; an **estimate** (commit times); two operator rulings and the lead's time between three runs are inside it | `git log --format='%h %cI' ca9ce1e342^..d3016afe29` |
| Cards added in Run A | 2 (E0.6, E2.7), both by E1.MC; 51 → 54 cards with E0.5 of Run 0's close | the same `awk` on `kanban.md`; section 3 |
| Full verify | 6,689 s, one run, guest test-01, `bad917cf3a`: 51 PASS, 2 FAIL of 53 stages; both failing stages fixed and re-run green by E2.MC; the other 49 stages were not re-run at `d3016afe29` | E2.MC receipt, row "Full verify" |
| Quick verify | 1,700 – 1,864 s, 5 runs | E2.MC receipt, row "Measured timings" |
| Merge check with the full verify | about 130 min (E2.MC) | E2.MC receipt, row "For the Run B projection" |
| Doc rules the checker lets through | 0 of 58 planted cases | E2.MC receipt, row R-18 |
| G-K, three ranges | exit 0, 0, 0 | the three commands of `acceptance-and-verification.md` G-K, output not printed |

### 8.2 The 1.5 rule and the 7-day rule (`workflow-instruction.md §12.2`)

Each ratio is the Run A measure over the figure this plan held at E0.P. The rule's limit is 1.5.

| Figure | E0.P | Run A | Ratio | Over 1.5? |
|---|---|---|---|---|
| Cards on the board | 51 | 54 | 1.06 | no |
| Cards in Run A | 17 | 19 | 1.12 | no |
| Run A wall clock against its high projection | 471 min | 529 min | 1.12 | no |
| Full verify | 6,255 s | 6,689 s | 1.07 | no |
| Quick verify (high) | 1,545 s | 1,864 s | 1.21 | no |
| Class M high | 113 min | 130 min | 1.15 | no |
| Class W high | 35 min | 38 min | 1.09 | no |
| Pack A checker lines (E4.1's work list) | 1,684 | 1,685 | 1.00 | no |

No figure passes 1.5. Dispatch does not stop for the 1.5 rule. Classes W and M take the Run A highs (section 2).

7-day rule: the command of section 4, run at this commit with those two bands, prints:

| Run | Cards | Not complete | Low | High |
|---|---|---|---|---|
| A | 19 | 0 | 0 min | 0 min |
| B | 17 | 17 | 93 min (1.6 h) | 438 min (7.3 h) |
| C | 6 | 6 | 86 min (1.4 h) | 399 min (6.7 h) |
| D | 5 | 5 | 280 min (4.7 h) | 522 min (8.7 h) |
| B – D | 28 | 28 | 459 min (7.7 h) | 1359 min (22.6 h; 0.94 days) |

The work left is under 7 days: no stop. The table of section 4 is the E0.P record and is kept as it was.

### 8.3 Run B, re-measured (an **estimate**)

- Cards: E3.1 – E3.5, E3.MC (lane `engine`); E4.1 – E4.3, E4.MC (lane `packa`); E5.1 – E5.6, E5.MC (lane `import`).
- Model figure: 93 – 438 min. Not in the model, added by hand: the three merge checks can collide on the cargo
  slots (up to one M, 130 min), and STC-47 now shares the 3-cargo limit and both guests (E2.MC found both guests
  held for most of its 130 min), so a lane can wait. Working figure for Run B: **1.6 h to about 10 h** (438 + 130
  = 568 min, rounded up); the wait for STC-47 has 1 measured card (E2.MC) and no spread.
- **The hold.** Q-1 (the Pack A write grant) and Q-2 (the Pack A keys) are not given. Lane `packa` (E4.1 – E4.MC)
  does not start without Q-1, so Run B cannot close without it; lanes `engine` and `import` can run and finish.
  A grant later than 2026-12-13 (launch + 7 days) is a 7-day stop by itself (section 6).
- For the Run B dispatch (from E2.MC's discoveries): E3.1's parser must refuse a `when` with no comparison, as the
  checker does since `307e94f939`; E4.1's list has 1,685 lines; a lane that adds a test runs
  `python3 scripts/test_inventory.py check` after its rebase.
- Not covered: 0 of 17 Run B cards have a measured twin of their own kind (a new crate, the Pack A repo, screens);
  the full verify has not run green on the tree at `d3016afe29` (49 of 53 stages last ran at `bad917cf3a`).

## 9. Run B report and the re-measured projection (the lead, 2026-12-07, at the Run B close)

Written by the lead after E3.MC, E4.MC and E5.MC returned `complete` (`origin/tranche-46` at `7481e657f4`). The
MCs were told not to edit this file.

### 9.1 Run B report

| Figure | Value | Command |
|---|---|---|
| Run B cards complete | 19 of 19 (17 at the start; E2.8 and E2.9 were found inside the run) | `awk -F'\|' '$10 ~ /^ B *$/ {n++; if ($5 ~ /^ complete *$/) c++} END{print c" of "n}' docs/stc/stc-46-rule-packs/kanban.md` |
| Board | 66 cards: 45 complete, 21 todo | `awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/ {n++; s[$5]++} END{print n; for (k in s) print k, s[k]}' docs/stc/stc-46-rule-packs/kanban.md` |
| Cards added in Run B | 12: E2.8, E2.9 (done in Run B); E0.7, E0.8, E0.9, E2.10, E3.6, E4.4, E5.7, E5.8, E5.9, E5.10 (Run C) | the same `awk`; section 3 |
| Run B wall clock | 508 min (8.5 h), `ed6b3528c7` 08:23 to `7481e657f4` 16:51; an **estimate** (commit times). Inside it: lane `packa` stood from 10:59 to 14:01 for the operator's ruling on E4.1 (182 min), and E2.9 lost one run | `git log --format='%h %cd' --date=format:%H:%M ed6b3528c7^..7481e657f4` |
| Workflow runs | 4: `wf_46ded78e-a0a` (rB), `wf_7f9e21b9-5f2` (rB2), `wf_826a4587-a43` (rB3), `wf_3de979cb-6ce` (rB4) | `progress.md ## Run handle` |
| Full verify | 53 PASS of 53 stages, 0 `test result: FAILED` lines, 2 runs on guest test-01: at `af90d55f98` (E5.MC) and at `47aab7f89a` (E3.MC; 7,165 s with the guest reset). This also covers the 49 stages not re-run at the Run A close | E3.MC and E5.MC receipts, rows "The full verify" |
| Quick verify | 1,591 – 1,958 s on a guest (6 runs); 4,912 s local with both guests held (1 run, E4.MC) | E4.MC receipt, "For the Run C projection" |
| Pack A | release `v0.2.0`, 1 pack asset, the checker gives 0 errors; `v0.1.0` kept; 11 of 11 derived values that hold a formula compute (the card said 13: + 1 added, − 3 made text-only by ruling (a)) | E4.3, E4.MC, E3.5 receipts; the lead: `gh release view v0.2.0 --json assets -q '.assets \| length'` in the Pack A checkout prints 1 |
| G-K, three ranges | exit 0, 0, 0 | the three commands of `acceptance-and-verification.md` G-K, output not printed |
| Lane trees | 0 dirty lines in each of `stc46-engine`, `-packa`, `-import`, `-checker` | `git -C .worktrees/stc46-<lane> status --porcelain \| awk 'END{print NR}'` |

The lead's return checks (`workflow-instruction.md §2.2`): 19 of 19 receipts hold the rows `closure check`, `RED`,
`Does not cover`; 18 of 19 board rows hold a SHA that is an ancestor of `origin/tranche-46` (14) or of the Pack A
repo's `main` (4 rows, E4.1 – E4.MC, 3 SHAs); 18 of 19 have `files_you_own.txt`. **The one short row is E5.6:** its row
says "(this commit)" with no SHA, and `artifacts/epic_5/e5.6/files_you_own.txt` is absent (its receipt gives the
closure list in words). Its code commit is `af90d55f98`, an ancestor of `origin/tranche-46`. Card E0.7 (Run C)
makes this check refuse such a return.

### 9.2 The 1.5 rule and the 7-day rule (`workflow-instruction.md §12.2`)

Each ratio is the Run B measure over the figure this plan held at the Run A close (section 8).

| Figure | Run A close | Run B | Ratio | Over 1.5? |
|---|---|---|---|---|
| Cards on the board | 54 | 66 | 1.22 | no |
| Cards in Run B | 17 | 19 | 1.12 | no |
| **Cards in Run C** | 6 | 16 | **2.67** | **yes** |
| Run B wall clock against its working figure | 568 min | 508 min | 0.89 | no |
| Full verify | 6,689 s | 7,165 s | 1.07 | no |
| Quick verify on a guest (high) | 1,864 s | 1,958 s | 1.05 | no |
| Quick verify, local with both guests held | 1,864 s | 4,912 s | 2.64 | yes (1 run; not the door's first path) |
| Class W high | 38 min | 65 min (E5.4, `a322412d5d` 09:09 to `d92c8df0bd` 10:14; an estimate, cargo waits inside) | 1.71 | yes |
| Class M high | 130 min | 184 min (E5.MC, `af90d55f98` 12:14 to `70541ff9b4` 15:18; an estimate) | 1.42 | no |
| Class S high | 78 min | 60 min (E5.5) | 0.77 | no |

**The 1.5 rule fires** on the Run C card count (and on two time figures). The lead stops dispatch: Run C does not
start until the operator replies to the question in `progress.md ## Operator questions`. Classes W and M take the
Run B highs (section 2).

7-day rule: the command of section 4, run at this commit with the new bands and the 12 new rows, prints:

| Run | Cards | Not complete | Low | High |
|---|---|---|---|---|
| 0, A, B | 45 | 0 | 0 min | 0 min |
| C | 16 | 16 | 86 min (1.4 h) | 507 min (8.4 h) |
| D | 5 | 5 | 280 min (4.7 h) | 603 min (10.1 h) |
| C – D | 21 | 21 | 366 min (6.1 h) | 1110 min (18.5 h; 0.77 days) |

The work left is under 7 days: no 7-day stop.

### 9.3 Run C, re-measured (an **estimate**)

- Cards (16): E6.1 – E6.5, E6.MC (lane `character`); E5.7 – E5.10 (lane `import`); E0.7 – E0.9 (lane `main`);
  E2.10 (lane `checker`); E3.6 (lane `engine`); E4.4 (lane `packa`). Six lanes; `START=E6.1`.
- Model figure: 86 – 507 min. Not in the model, added by hand: Run B ran 508 min where the model's high was 438
  (1.16), most of it one operator wait and cargo waits; six lanes on 3 cargo slots wait more than three did. Working
  figure for Run C: **1.4 h to about 12 h** (507 × 1.16 = 588, plus one M of 130 for a slot collision = 718 min).
- STC-47 is paused until 2026-12-09 (its `progress.md ## Pause`), so before that date Run C has the 3 cargo slots
  and both guests to itself.
- For the Run C dispatch: E6.5 holds E3.5's gap (no Pack A character wears armor through the creation steps: 0 of 7
  pick lists pick an `item`); E5.7 holds `gate` and so does E6.5: they are serial on that token; two baseline
  floors are stale (desktop 1578 → 1598, frontend files 231 → 233), for the next card that holds `gate`; a second
  run that names a card another live run holds makes a duplicate dispatch (Run B: E3.MC, E4.MC), so each run's
  `only` list must not overlap a live run's.
- Not covered: 0 of 16 Run C cards have a measured twin of their own kind beyond W, S and M (a saved shape, the
  print, a CI run on two more systems); E5.7's class is a bracket, not a measure.

