# The first click of every tab (limit 1000 ms)

Made by E7.8 (CODEX-508), 2026-12-29. The guard is E7.7's (`apps/desktop/scripts/ui-smoke/tab-timing.json`, limit
`{'ms': 1000, 'clicks': 3}`: `python3 -c "import json;print(json.load(open('apps/desktop/scripts/ui-smoke/tab-timing.json'))['limit'])"`);
this card changed neither the spec nor the guard. All runs on this host (a shared host, a dev build at opt-level 2 for
the screen rows, the release profile for the engine timing), through the door.

## The two commands

- Screen rows (the three limited rows):
  `RUN_DESKTOP_LAUNCH_TIMEOUT=3600 RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-8 node scripts/ui-smoke/run.mjs --spec tab-timing.json --only tab-timing-default-character,tab-timing-committed-character,tab-timing-heavy-oracle --out $HOME/smoke-stc51-e7-8'`
- Engine timing: `RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --release --locked --manifest-path apps/desktop/src-tauri/Cargo.toml tab_command_timing -- --ignored --nocapture`

Logs (on this host, not in the repo): screen before `$HOME/smoke-stc51-e7-8.before.kept.log`, screen after
`$HOME/smoke-stc51-e7-8.after2.log` (and the middle run `$HOME/smoke-stc51-e7-8.after1.log`); engine before
`$HOME/e7-8-engine-before.kept.log`, engine after `$HOME/e7-8-engine-after.log`.

Re-derive each click of a tab (1st, 2nd, 3rd visit, total ms), per log:
`awk '/^TAB-TIMING/ { split($0, f, " [|] "); row=f[1]; sub(/^TAB-TIMING /, "", row); if (f[2] ~ /^open/) next; k=row" | "f[2]; match(f[3], /total [0-9]+/); v[k]=v[k] " " substr(f[3], RSTART+6, RLENGTH-6) } END { for (k in v) print k " |" v[k] }' <log> | sort`
Judged clicks over the limit (the open and the first Gear visit left out, as the guard does):
`grep -a '^TAB-TIMING' <log> | awk -F' [|] ' '$2 ~ /^open/ {next} $2=="Gear" && !g[$1]++ {next} {match($3,/total [0-9]+/); t=substr($3,RSTART+6,RLENGTH-6)+0; n++; if(t>1000) o++} END{print n, o+0}'`

## Measure before (code `87a3b098149`, origin/tranche-51)

Summary line: `0/3 green, 3 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)`; `grep -a TAB-LIMIT <log>`:
default Spells 1731, Traits 1105, Class Features 2230; committed Spells 2946, Class Features 5633; heavy Spells 6075,
Traits 1565, Background 5497, Class Features 9214, Misc 2300 ms. Judged clicks over 1000 ms: 12 of 150.

The tabs over the limit, each click in ms (1st, 2nd, 3rd), and what takes the time on the click that is over:

| Row | Tab | Clicks | Click over | What takes the time (that click's line) |
|---|---|---|---|---|
| default | Spells | 1731 91 79 | 1st | `list_spells` 1673 ms (the spell catalog, once per app run); `list_progression_ledger` 778 ms |
| default | Traits | 1105 641 662 | 1st | `list_ability_options` 394 ms + screen 711 ms |
| default | Class Features | 2230 456 518 | 1st | `list_class_feature_descriptions` 2015 ms and `..._feat_bridge_...` 1648 ms (catalogs, once per app run); `list_ability_options` 673 to 691 ms |
| committed | Spells | 2946 84 82 | 1st | `list_progression_ledger` 2908 ms |
| committed | Class Features | 5633 558 501 | 1st | `list_ability_options` 5560 ms |
| heavy | Spells | 6075 95 102 | 1st | `list_progression_ledger` 6028 ms |
| heavy | Traits | 1565 940 868 | 1st | `list_ability_options` 964 ms + screen 601 ms |
| heavy | Background | 5497 229 205 | 1st | `list_ability_options` 5357 ms |
| heavy | Class Features | 9214 1949 1895 | all three | 1st: `list_ability_options` 8744 to 9146 ms; 2nd and 3rd: see below |
| heavy | Misc | 2300 207 200 | 1st | `list_ability_options` 2133 ms |

Engine timing before, release, `first` ms (the first call of the process) and `again`: `list_progression_ledger`
2803 / 4806 / 5890 ms on fighter / rogue / oracle, again 0 ms each; `list_ability_options (class_features)` 3294 / 6444
/ 7307 ms, again 0 to 1 ms; `(misc)` 624 / 1315 / 1729; `(background)` 189 / 892 / 1242; `(traits)` 232 / 540 / 640;
`list_class_feature_descriptions` 1525 ms on its first call of the run, then 15 to 24 ms; `list_spells` 742 to 1189 ms
on every call (`grep -a ENGINE $HOME/e7-8-engine-before.kept.log`).

**Proven causes.** (1) Every first click of Spells, Background, Class Features, Misc and Traits waits for the first
engine compute of its answer (the kept answers of E7.6 serve only a second ask). (2) The first Spells and Class
Features click of the app run loads a catalog (`list_spells`, `list_class_feature_descriptions` and its feat bridge).
(3) **A correction of E7.7's split:** the heavy row's repeat Class Features clicks (1949, 1895 ms) are not engine time.
The four `list_ability_options` answers are kept (engine `again` 0 ms), yet each shows the same 1806 to 1857 ms: they
wait for the screen. The sub-tab's reference section makes one row per class feature description no engine row claims,
on every visit: 362 rows on the committed fighter and 1314 on the oracle. These two counts come from a one-off run
outside the repo, not re-derivable from a repo command: a release build of `tab_command_timing.rs` with a probe test
added wrote the two descriptions catalogs and the two imported characters' sheets to JSON, and
`apps/desktop/node_modules/.bin/tsx` ran `unmatchedClassFeatureDescriptions` (with `parseHeldClasses`) on them three
times: 362 and 1314 rows, 4 to 17 ms of compute each time, so the time is making the rows, not finding them. The
committed row's 501 to 558 ms on a repeat click is the same cost on 362 rows (the default character was not dumped).
(Retro correction event in `docs/retro/events/stc51-e7-8.jsonl`.)

## What changed

- `sheet_compute_cache::ready_tab_answers` (called by the command `load_saved_character` after its load): the ledger
  and each Abilities sub-tab's options are computed, each on a thread of its own, off the command's thread. Each is a
  read of the files under the root, so it runs without the character files lock; a write while one computes leaves
  that result unkept (E7.6's digest check). `kept_answer` now lets an ask of an answer that another thread is computing
  for the same saved state wait for it, so a click during that work does not compute it again.
- The sheet asks the spell catalog and the class feature descriptions (and its feat bridge) at its open; each loads
  once per app run (`catalogOnce`).
- The Class Features reference rows are made 40 at a time, as a sentinel below the last row nears the view
  (`IntersectionObserver`); without it (a static render) every row is made at once.
- A CSS hint (`content-visibility: auto`) on those rows and on a sub-tab's option rows was tried at `71bcf356b9f` and
  taken out again: on that run the heavy row's Class Features clicks were still 1749, 1386 and 1499 ms
  (`$HOME/smoke-stc51-e7-8.after1.log`, `2/3 green, 1 red`).

## Measure after (code `bf58ae06759` for the screen rows; `1bac151111c` for the engine timing)

Summary line: `3/3 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)`; `grep -a TAB-LIMIT <log>`: each of the
three rows `ok | limit 1000 ms, 3 clicks, worst click decides`, no `OVER` line. Judged clicks over 1000 ms: 0 of 150;
the worst judged click is heavy Traits 719 ms.

| Row | Spells | Traits | Background | Class Features | Misc |
|---|---|---|---|---|---|
| default | 151 106 86 | 685 718 679 | 184 203 201 | 157 137 134 | 93 90 98 |
| committed | 92 78 83 | 675 613 650 | 206 179 206 | 188 194 185 | 108 112 110 |
| heavy | 69 69 71 | 673 616 719 | 189 173 182 | 216 207 215 | 109 93 114 |

Traits is now its screen work (613 to 719 ms on every click; its commands 16 to 42 ms): under the limit with 281 ms to
spare on the worst click. That screen work is not changed by this card.

Engine timing after, release (`grep -a ENGINE $HOME/e7-8-engine-after.log`): `ready_tab_answers (8 threads, off the
load's thread)` takes 3283 / 6715 / 7928 ms of wall time on fighter / rogue / oracle after the load; then every
`list_progression_ledger` and `list_ability_options` line reads `first 0 ms` (traits `first 1 ms`).

## The open and the first Gear visit (not judged)

| Row | open before | open after | change | first Gear before | first Gear after |
|---|---:|---:|---:|---:|---:|
| default | 8938 | 3747 | -5191 | 44508 | 35284 |
| committed | 1249 | 1390 | +141 | 6450 | 2377 |
| heavy | 7975 | 8241 | +266 | 12796 | 12785 |

Re-derive: `grep -a 'TAB-TIMING' <log> | awk -F' [|] ' '$2 ~ /^open/ || ($2=="Gear" && !g[$1]++) {print $1, $2, substr($3,1,20)}'`.
The default row's open is dominated by `list_class_creation_roster` (7357 ms before, a catalog, its first call of the
app run; 22051 ms on the middle run), so its fall is that catalog's spread between runs, not this card. The open
returns before the made-ready work starts, so its own time does not include it; the committed and heavy rows read
141 and 266 ms more, which may be the catalogs the sheet now asks at its open, or the shared host (a guess: one run
each). The first Gear visit is the one-time move (E9.2) and E7.7's to judge; this card changes nothing for it.

**Does not cover:** a Starfinder or Cyberpunk RED character (their sub-tabs go through the same code; not run); the
operator samples' rows (not run); the alpha's release build of the screen (the operator's reading is item 11's
acceptance); a click before the made-ready work has started (a click sent within the few ms between the load's answer
and the threads' first ask computes its answer itself, as before).
