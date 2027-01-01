# Tab switch timing after E7.1 to E7.5, and after E7.6's kept answers

Made by E7.6 (CODEX-467) on 2026-12-29. The "before" is the re-measure the card starts with (E7.1 to E7.5 and every
card E7.6 waits for are on `tranche-51`); the "after" is the same spec on E7.6's code. E0.4's figures
(`artifacts/E0/tab-switch-receipt.md`) are the package's first measure; this page does not replace them.

## How it was measured

Both runs on this host, through the door, every row of `apps/desktop/scripts/ui-smoke/tab-timing.json`:

`RUN_DESKTOP_LAUNCH_TIMEOUT=3600 CODEX_TAB_TIMING_SAMPLE_DIR=$HOME/workspace/outbox/codex/samples RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-6 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e7-6'`
(`--out $HOME/smoke-stc51-e7-6-after` for the after run). The launch budget is raised because the first try at the
default 900 s ran out on a cold build with every row `not-run` (retro incident, key
`ui-smoke-cold-build-launch-timeout`).

| Run | Code | Result |
|---|---|---|
| before | `4286ff536ad` (origin/tranche-51 at the card's start) | `6/6 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 6 rows)` |
| after | `c4714fcd3c7` (the card's code commit, before the rebase onto tranche-51) | `6/6 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 6 rows)` |

What the numbers are and are not: as E0.4's page says. A dev build at opt-level 2 on a shared host (load average 8 to
16 during the runs, `uptime`), so the absolute figures are this host's; the ratio between the two runs is the
finding.

## Sums over the 18 timed tabs of each row (ms)

Re-derive from a run log: `grep -a TAB-TIMING <log> | awk -F' [|] ' '{r=$1; split($3,a," "); t[r]+=a[2]; c[r]+=a[6]; s[r]+=a[10]; if($2!="open (Load)" && a[2]>1000) over[r]++} END{for(r in t) print r, t[r], c[r], s[r], over[r]+0}'`
(the last figure: the row's tab switches over the 1000 ms limit of D-7, the open not counted; denominator 17 switches
per row).

| Row | before: total = commands + screen; switches over 1000 ms | after: total = commands + screen; switches over 1000 ms |
|---|---|---|
| default-character | 90649 = 86206 + 4443; 5 of 17 | 61568 = 58533 + 3035; 4 of 17 |
| committed-character | 32731 = 28717 + 4014; 6 of 17 | 18924 = 16301 + 2623; 4 of 17 |
| heavy-rogue | 58858 = 55155 + 3703; 6 of 17 | 27802 = 25270 + 2532; 5 of 17 |
| heavy-oracle | 80998 = 77657 + 3341; 7 of 17 | 50579 = 47276 + 3303; 7 of 17 |
| sample-1 | 44497 = 40510 + 3987; 5 of 17 | 33271 = 28977 + 4294; 5 of 17 |
| sample-2 | 36461 = 32474 + 3987; 6 of 17 | 22288 = 19024 + 3264; 5 of 17 |

By place (E0.4's check), `sample-1` is the second sample (Swashbuckler 10 / Gunslinger 1) and `sample-2` the first
sample (Skald 8 / Shifter 1).

**The measure still needs the build:** before the card, 35 of the 102 timed switches were over the limit; after it,
30 of 102 are (`awk -F'|' '$2!="open (Load)" && $4>1000' <the table below as row|tab|before|after>`, and `$3>1000`
for before). So the card did not close on its first branch (no code); it built the kept answers.

## Why the kept answers help on a first visit

The dev build mounts the screen under React's StrictMode (`apps/desktop/src/main.tsx`), which runs each effect
twice, so each tab sends each of its commands twice. The second call waited for the first behind the character
files lock and then computed the same answer again. Now it reads the kept one. Count of the heavy calls in the
after log (the same in the before log): `list_ability_options` 78, `list_progression_ledger` 12,
`load_saved_character` 10
(`grep -a TAB-TIMING <log> | awk -F' [|] ' '{n=split($4,x,", "); for(i=1;i<=n;i++){split(x[i],y," "); if(y[1]~/^(list_ability_options|list_progression_ledger|load_saved_character)$/) c[y[1]]++}} END{for(k in c) print k, c[k]}'`).
Example, heavy-oracle Class Features: before 26139 ms (`list_ability_options` 13271, 13815, 25343, 26114 ms), after
11138 ms (10543, 11015, 11019, 11018 ms: the repeats end within a few ms of the first). The release build the alpha
holds does not run effects twice, so on the alpha the gain is on a revisit of an unchanged character (a reopen, the
gear description after the load, a sub-tab seen again), not on the first visit.

## Still over the limit after E7.6 (for E7.7, D-7)

30 switches over 1000 ms, all in backend commands (the largest screen time of one switch is 844 ms, heavy-oracle
Traits: `grep -a TAB-TIMING <after log> | awk -F' [|] ' '{split($3,a," "); if(a[10]>m){m=a[10]; w=$1" "$2}} END{print m, w}'`):
Gear on five rows (all but heavy-rogue, whose Gear is 415 ms; the one-time move and its reloads; a guess, not split by command here),
Spells (`list_progression_ledger`), Class Features and Traits on all six rows (`list_ability_options`), Misc on
heavy-rogue, heavy-oracle and both samples, Background on heavy-rogue and heavy-oracle, Archetype on heavy-oracle
(5 + 6 + 6 + 6 + 4 + 2 + 1 = 30). D-7: a tab still over the limit after E7.1 to E7.6 is a
blocker for E7.7, not a deferral.

## Every timed tab, before and after (ms, click to settled)

| Row | Tab | before (ms) | after (ms) |
|---|---|---:|---:|
| default-character | open (Load) | 17650 | 16503 |
| default-character | Defense | 129 | 136 |
| default-character | Gear | 59152 | 36539 |
| default-character | Spells | 2062 | 1598 |
| default-character | Pets | 54 | 34 |
| default-character | Abilities (opens on Feats) | 284 | 212 |
| default-character | Racial Abilities | 692 | 397 |
| default-character | Traits | 1731 | 1173 |
| default-character | Archetype | 964 | 407 |
| default-character | Background | 529 | 335 |
| default-character | Class Features | 3642 | 2460 |
| default-character | Misc | 1957 | 731 |
| default-character | Feats | 68 | 57 |
| default-character | Actions | 376 | 187 |
| default-character | Custom | 73 | 62 |
| default-character | Biography | 904 | 530 |
| default-character | Notes | 303 | 153 |
| default-character | Weapons | 79 | 54 |
| committed-character | open (Load) | 2781 | 1304 |
| committed-character | Defense | 78 | 61 |
| committed-character | Gear | 3080 | 6450 |
| committed-character | Spells | 8983 | 3088 |
| committed-character | Pets | 51 | 29 |
| committed-character | Abilities (opens on Feats) | 214 | 136 |
| committed-character | Racial Abilities | 131 | 61 |
| committed-character | Traits | 1965 | 1028 |
| committed-character | Archetype | 1110 | 532 |
| committed-character | Background | 626 | 417 |
| committed-character | Class Features | 10335 | 4044 |
| committed-character | Misc | 2053 | 913 |
| committed-character | Feats | 128 | 87 |
| committed-character | Actions | 274 | 190 |
| committed-character | Custom | 81 | 35 |
| committed-character | Biography | 416 | 275 |
| committed-character | Notes | 284 | 226 |
| committed-character | Weapons | 141 | 48 |
| heavy-rogue | open (Load) | 7939 | 5622 |
| heavy-rogue | Defense | 94 | 53 |
| heavy-rogue | Gear | 772 | 415 |
| heavy-rogue | Spells | 16232 | 5267 |
| heavy-rogue | Pets | 40 | 29 |
| heavy-rogue | Abilities (opens on Feats) | 192 | 124 |
| heavy-rogue | Racial Abilities | 103 | 53 |
| heavy-rogue | Traits | 2729 | 1406 |
| heavy-rogue | Archetype | 1670 | 915 |
| heavy-rogue | Background | 2086 | 3247 |
| heavy-rogue | Class Features | 21627 | 8142 |
| heavy-rogue | Misc | 4122 | 1792 |
| heavy-rogue | Feats | 122 | 81 |
| heavy-rogue | Actions | 400 | 238 |
| heavy-rogue | Custom | 90 | 39 |
| heavy-rogue | Biography | 312 | 183 |
| heavy-rogue | Notes | 255 | 140 |
| heavy-rogue | Weapons | 73 | 56 |
| heavy-oracle | open (Load) | 10726 | 7730 |
| heavy-oracle | Defense | 86 | 47 |
| heavy-oracle | Gear | 14177 | 13860 |
| heavy-oracle | Spells | 16293 | 7814 |
| heavy-oracle | Pets | 52 | 34 |
| heavy-oracle | Abilities (opens on Feats) | 149 | 91 |
| heavy-oracle | Racial Abilities | 111 | 95 |
| heavy-oracle | Traits | 3432 | 2128 |
| heavy-oracle | Archetype | 1714 | 1296 |
| heavy-oracle | Background | 2184 | 2431 |
| heavy-oracle | Class Features | 26139 | 11138 |
| heavy-oracle | Misc | 4917 | 2624 |
| heavy-oracle | Feats | 99 | 81 |
| heavy-oracle | Actions | 297 | 382 |
| heavy-oracle | Custom | 63 | 89 |
| heavy-oracle | Biography | 174 | 233 |
| heavy-oracle | Notes | 311 | 442 |
| heavy-oracle | Weapons | 74 | 64 |
| sample-1 | open (Load) | 4701 | 5946 |
| sample-1 | Defense | 93 | 82 |
| sample-1 | Gear | 10594 | 10282 |
| sample-1 | Spells | 9042 | 4669 |
| sample-1 | Pets | 37 | 40 |
| sample-1 | Abilities (opens on Feats) | 143 | 125 |
| sample-1 | Racial Abilities | 95 | 75 |
| sample-1 | Traits | 1705 | 1415 |
| sample-1 | Archetype | 744 | 510 |
| sample-1 | Background | 847 | 981 |
| sample-1 | Class Features | 12313 | 5820 |
| sample-1 | Misc | 2530 | 1452 |
| sample-1 | Feats | 87 | 175 |
| sample-1 | Actions | 281 | 365 |
| sample-1 | Custom | 54 | 108 |
| sample-1 | Biography | 386 | 448 |
| sample-1 | Notes | 753 | 646 |
| sample-1 | Weapons | 92 | 132 |
| sample-2 | open (Load) | 4070 | 3682 |
| sample-2 | Defense | 83 | 72 |
| sample-2 | Gear | 7056 | 7741 |
| sample-2 | Spells | 5839 | 2736 |
| sample-2 | Pets | 69 | 61 |
| sample-2 | Abilities (opens on Feats) | 143 | 104 |
| sample-2 | Racial Abilities | 102 | 60 |
| sample-2 | Traits | 2148 | 1179 |
| sample-2 | Archetype | 652 | 454 |
| sample-2 | Background | 1165 | 666 |
| sample-2 | Class Features | 11176 | 3473 |
| sample-2 | Misc | 2497 | 1069 |
| sample-2 | Feats | 123 | 56 |
| sample-2 | Actions | 396 | 313 |
| sample-2 | Custom | 72 | 63 |
| sample-2 | Biography | 420 | 266 |
| sample-2 | Notes | 300 | 199 |
| sample-2 | Weapons | 150 | 94 |
