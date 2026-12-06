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
| W: work card; its own targeted tests; low = E2.1's 9 min, high = a card that also runs the quick verify (33 min, rounded up) | 9 | 35 |
| S: screen card; W plus one UI smoke run (182 – 2,568 s) | 12 | 78 |
| P: print card; W plus the print goldens (104 s) | 11 | 37 |
| M: merge check; low = E0.MC with a quick verify (33 min), high = the full verify (6,255 s) plus 9 min | 33 | 113 |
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
