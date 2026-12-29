# Tab switch guard (limit of 1000 ms)

Made by E7.7 (CODEX-468), 2026-12-29. The guard is `apps/desktop/scripts/ui-smoke/tab-timing.json` (`limit`, rows with
`limited`) with `run.mjs` `judgeRowLimit` and `lib/tabTiming.mjs` `judgeTabLimits`. A row clicks every timed tab 3 times
in all; the worst click of a tab decides; the open (`once`) and the first Gear visit (`firstExempt`, the one-time move)
are not judged; fewer clicks than stated fails the row.

## Run

Code `b1c016785f5` on origin/tranche-51 base `d412373170e`, this host, a dev build at opt-level 2 (not the alpha), through the door:
`RUN_DESKTOP_LAUNCH_TIMEOUT=3600 RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && RUN_DESKTOP_AGENT=stc51-e7-7 node scripts/ui-smoke/run.mjs --spec tab-timing.json --only tab-timing-default-character,tab-timing-committed-character,tab-timing-heavy-oracle --out $HOME/smoke-stc51-e7-7'`
Result: `0/3 green, 3 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)`. The guard did its job: every red row is a tab over the limit.

Worst click per over-limit tab, ms (the open and the first Gear visit not counted); re-derive:
`grep -a TAB-LIMIT $HOME/smoke-e7-7.log`; split of the worst click: `grep -a TAB-TIMING $HOME/smoke-e7-7.log | awk -F' [|] ' '{split($3,a," "); k=$1" | "$2; if(a[2]>w[k]){w[k]=a[2]; c[k]=a[6]; s[k]=a[10]}} END{for(k in w) print k, w[k], "cmd", c[k], "screen", s[k]}'`

| Tab | default | committed | heavy-oracle | Where the time is |
|---|---:|---:|---:|---|
| Class Features | 2424 | 5674 | 9357 | backend `list_ability_options` (screen 69 to 235 ms) |
| Spells | 1615 | 3198 | 6146 | backend `list_progression_ledger` (screen 48 to 65 ms) |
| Traits | 1056 | 1041 | 1540 | screen 625 to 680 ms and `list_ability_options` |
| Background | under | under | 2836 | backend (screen 148 ms) |
| Misc | under | under | 1997 | backend (screen 138 ms) |

Denominator: 3 rows, 3 clicks of each tab per row. Gear (not judged on its first visit) reads, on its first visit, default 40766 ms, committed 5515 ms and heavy-oracle 12704 ms; whether a later Gear visit is under the limit is in the log (`grep -a 'TAB-TIMING.*| Gear' $HOME/smoke-e7-7.log`: the later visits are 114 to 331 ms, from `awk` over those lines).

## Blocker (D-7)

Tabs still over 1000 ms after E7.1 to E7.6: Class Features, Spells, Traits on all three rows; Background and Misc on the heavy row. E7.6's re-measure listed the same tabs (`tab-switch-after.md`). What was tried: nothing in this card (it owns the check only; its Owns hold no engine or command file). The kept answers of E7.6 serve a repeat click only in part: the worst of 3 clicks is still the first. The found card is CODEX-508 (filed 2026-12-29, subtask of CODEX-439, relates to CODEX-468): a card on `list_ability_options` and `list_progression_ledger` first-compute cost (and Traits' screen work, about 650 ms), owned by the lead.

The acceptance of item 11 is the operator's reading on the alpha, not this run (dev build, shared host).
