# Tab switch guard (limit of 1000 ms)

Made by E7.7 (CODEX-468), 2026-12-29. The guard is `apps/desktop/scripts/ui-smoke/tab-timing.json` (`limit`, rows with
`limited`) with `run.mjs` `judgeRowLimit` and `lib/tabTiming.mjs` `judgeTabLimits`. A row clicks every timed tab 3 times
in all; the worst click of a tab decides; the open (`once`) is not judged, and a first Gear visit (`firstExempt`) is exempt only when its
command record holds the one-time move's write; a second load's first Gear visit is judged; fewer clicks than stated fails the row.

## Run (run 11, attempt 1)

Code `3f0e9615f52` (origin/tranche-51, holds E7.8, E7.9, E7.10, E7.11, E9.25, E9.26, E9.27), this host, a dev build at opt-level 2 (not the alpha), host load average 0.70 at the start (`uptime`), through the door:
`RUN_DESKTOP_LAUNCH_TIMEOUT=3600 RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-7 node scripts/ui-smoke/run.mjs --spec tab-timing.json --only tab-timing-default-character,tab-timing-committed-character,tab-timing-heavy-oracle --out $HOME/smoke-stc51-e7-7'`
Log (this host only): `$HOME/smoke-e7-7.run11.log`. Result: `3/3 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)`; `grep -a TAB-LIMIT` prints three `ok` lines (limit 1000 ms, 3 clicks, worst click decides). No guard code changed in this attempt.

Judged clicks (every `TAB-TIMING` line that is not an open): 159 lines, 0 over 1000 ms, worst 480 ms (default row, Biography):
`awk '/^TAB-TIMING/ && !/open \(/{split($0,a," [|] "); if(match(a[3],/total [0-9]+/)){v=substr(a[3],RSTART+6,RLENGTH-6)+0; c++; if(v>1000)o++; if(v>w){w=v;l=a[1]" | "a[2]}}} END{print c,o+0,w,l}' $HOME/smoke-e7-7.run11.log`
Worst click per tab, the tabs that were over the limit in attempt 1 (ms; default / committed / heavy-oracle): Class Features 183 / 154 / 185; Spells 137 / 101 / 83; Traits 83 / 67 / 66; Background 67 / 64 / 59; Misc 48 / 57 / 62. First Gear visit: 168 / 143 / 173. Attempt 1 read Class Features 2424 / 5674 / 9357, Spells 1615 / 3198 / 6146, Traits 1056 / 1041 / 1540, Background 2836 and Misc 1997 on the heavy row, first Gear visit 40766 / 5515 / 12704.
Per-tab table: `awk '/^TAB-TIMING/{split($0,a," [|] "); if(match(a[3],/total [0-9]+/)){v=substr(a[3],RSTART+6,RLENGTH-6)+0; k=a[1]"|"a[2]; if(v>m[k])m[k]=v}} END{for(k in m) print k, m[k]}' $HOME/smoke-e7-7.run11.log | sort`
Opens (not judged, `once`): default 3585 ms, committed 2941 ms, heavy-oracle 20457 ms (the heavy open holds `load_saved_character` twice, 10884 and 7196 ms, and one `move_equipment_copy`, 2155 ms). Second loads of the committed and heavy characters (the move already saved): 243 and 247 ms.

## Does not cover

- A data-tab click sent while the made-ready work of a fresh load still runs waits for that work; the rows wait for it before their first judged click, so it is load time and is not judged (accepted, D-74).
- The one-time move at the open, behind a loading note: the open is not judged and gets slower by the move (heavy row: `move_equipment_copy` 2155 ms in the open line); accepted as load time (D-80).
- The operator's two samples (not on these rows); the alpha's release build; any tab or click shape outside the 3 rows and 3 clicks.
- A dev build on one host at a load of 0.70: one run is not a bound. The acceptance of item 11 is the operator's reading on the alpha, not this run.
