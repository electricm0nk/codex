# Small systems lane: progress (one line per job step and per system)

Start again rule: go on from the first line that is not `done`. Each system line: books done, held, records, the
head of its branch. Counts come from each system's status file totals line
(`grep '^Totals' docs/stc/system-lanes/<S>-status.md` on `system/<S>`).

- job 1 M1: done (`19aaf5309b`)
- job 1 M2: done (`f65b437e70`)
- job 1 M3: done (`e95f314647`)
- job 1 M4: done (5 books committed again, 10 unchanged, 0 red, 0 held)
- job 1 M5: done (counts in `modern-fix.md`)
- job 1 receipt: done (`docs/stc/system-lanes/modern-fix.md`, `FIX LANE modern: DONE`)
- deadlands: done (books done 0, held 5, red 0, records 0; head of system/deadlands aa69e0a261)
- darwins_world_2: done (books done 0, held 2, red 0, records 0; head of system/darwins_world_2 f1cf640da9)
- sidewinder: done (books done 0, held 2, red 0, records 0; head of system/sidewinder 26ae9d20b7)
- spycraft: done (books done 0, held 2, red 0, records 0; head of system/spycraft 9f07fff766)
- gaslight: done (books done 0, held 1, red 0, records 0; head of system/gaslight 157668e6ac)
- sagaborn_rpg: done (books done 0, held 1, red 0, records 0; run refused: 2 non-UTF-8 files; head of system/sagaborn_rpg a59733b221)
- 5e: done (books done 0, held 2, red 0, records 0; head of system/5e bd07573d2c)
- fantasy_craft: done (books done 0, held 1, red 0, records 0; head of system/fantasy_craft 0741f2095d)

All eight systems: 0 books committed, 16 held (`grep -h "^- " docs/stc/system-lanes/small-systems.md`, the held counts summed: 5+2+2+2+1+1+2+1).

SMALL SYSTEMS LANE: DONE
