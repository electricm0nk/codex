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

## The first Gear visit (E7.9, CODEX-512, 2026-12-30)

Added by E7.9. Same two commands as above, with `RUN_DESKTOP_AGENT=stc51-e7-9` and `--out $HOME/smoke-stc51-e7-9`.
Logs (this host, not in the repo): screen before = E7.8's after run `$HOME/smoke-stc51-e7-8.after2.log` (code
`bf58ae06759`; E7.9 changed nothing it ran before measuring, so that run stands as the before, AGENTS.md rule 10);
screen after `$HOME/smoke-stc51-e7-9.after1.log` (code `10789589772`) and `$HOME/smoke-stc51-e7-9.after2.log` (code
`d065ef91d56`); engine before `$HOME/e7-9-engine-before.log` (code `446f232ceb0`), engine after
`$HOME/e7-9-engine-after.log` (code `10789589772`).

Re-derive the open and the first Gear visit of each load, per log:
`grep -a '^TAB-TIMING' <log> | awk -F' [|] ' '{row=$1; sub(/^TAB-TIMING /,"",row)} ($2 ~ /^open/ || $2 ~ /^Gear/) && !seen[row"|"$2]++ {match($3,/total [0-9]+/); print row, "|", $2, "|", substr($3,RSTART+6,RLENGTH-6)}'`
The move's own time (its writes, the reload and the custom read on that line):
`grep -a '^TAB-TIMING' <log> | awk -F' [|] ' '$2=="Gear" {n=split($4,x,", "); s=0; for(i=1;i<=n;i++){split(x[i],y," "); if(y[1] ~ /^(move_equipment_copy|load_saved_character|load_character_custom)$/) s+=y[2]}; if(s>0) print $1, s}'`

### What each command of the first Gear visit is (measured before)

| Row | First Gear visit, ms | Its commands, and what each is |
|---|---:|---|
| default | 35284 | `list_equipment_catalog` 35125 ms: the catalog's first load of the app run (runs on the first Gear visit of every app run); `list_held_equipment` x2 (every load). No move. |
| committed | 2377 | `list_held_equipment` x2 (every load); the one-time move: `move_equipment_copy` 279 ms, `list_held_equipment` (its re-read), `load_saved_character` 1377 ms and `load_character_custom` 55 ms (the one reload). |
| heavy | 12785 | the same shape: `move_equipment_copy` 5106 ms, `load_saved_character` 7275 ms. |

Engine timing before, release (`grep -a 'ENGINE.*list_equipment_catalog' $HOME/e7-9-engine-before.log`):
`list_equipment_catalog` first 31727 / 30732 / 32034 ms on fighter / rogue / oracle, again 32442 / 27762 / 36513 ms:
the command built the whole catalog on every call.

**Proven cause (the default row).** The build spends its time in the description join: a one-off probe (a release
test added for the measure and taken out again, so not re-derivable from a repo command) read the build at 56541 ms, of
which `converted_description` for every row was 50317 ms (37756 ms on a second run), the body slots 8 ms, the names 4
ms. In that join, the disambiguated-variant step (`src/rules_core/converted_prose.rs`) walked every rule of the
converted package for each row it reached. With the step reading only the ids under its `<bare>__` prefix (a range of
the ordered map), the same probe read the build at 4294 ms cold (the package and the corpus walk of the body slots,
once per process), `converted_description` 82 ms, and a second build 136 ms.

### What changed

- `converted_prose.rs`: the disambiguated-variant step reads the range of its prefix, not every rule (claimed,
  `artifacts/claims.tsv`). A test pins that the range holds exactly the ids a walk of every rule finds.
- `list_equipment_catalog` serves the one build of the app run (`built_catalog`, already used by the Market).
- The sheet asks the gear catalog at its open (`loadGearCatalog`, once per app run), like the spell catalog.
- The guard: `firstExempt` leaves a first Gear visit unjudged only when its command record holds
  `move_equipment_copy` (`lib/tabTiming.mjs` `judgedTimings`); every other first Gear visit is judged.
- The two imported limited rows load their character a second time (the sheet's close button, the character, the
  open labelled `open (second load)`) and time `Gear (second load)`, judged, with the same 15000 ms quiet window, so
  the made-ready work of that load is still waited for (D-74).

### Measure after

Engine timing after, release (`grep -a 'ENGINE.*list_equipment_catalog' $HOME/e7-9-engine-after.log`): first 21 / 16
/ 21 ms, again 24 / 16 / 16 ms (the package and the body slots are already read by the import in that process).

| Row | First Gear before | First Gear after (run 1 / run 2) | Judged? | Second load: open / first Gear | Move's own time (run 2) |
|---|---:|---:|---|---|---:|
| default | 35284 | 361 / 478 | yes, no move on its line | (no second load: nothing to move) | none |
| committed | 2377 | 5138 / 2327 | no: its line holds `move_equipment_copy` | 326 / **403** ms, judged | 1693 ms (`move_equipment_copy` 294) |
| heavy | 12785 | 15613 / 12887 | no: its line holds `move_equipment_copy` | 423 / **364** ms, judged | 12325 ms (`move_equipment_copy` 3118) |

Summary lines: run 1 `1/3 green, 2 red` (the default row `ok`; the two other rows failed at the second load's first
step, a step fixed in `d065ef91d56`); run 2 `2/3 green, 1 red`: the committed and heavy rows `ok`, every `Gear
(second load)` click 265 to 403 ms; the default row `OVER | Traits 1031 ms` (Traits clicks 857, 1031, 804 ms, screen
766 to 987 ms of each). On run 1, with the same code for the default row, its Traits clicks were 736, 683, 654 ms and
the row was `ok`. Traits is no file of this card; the run-2 open of the default row reads
`list_class_creation_roster` 12756 ms (775 ms on run 1), and the host's load average read 11.47 just after the run
(`uptime`): a loaded host, a guess, one run each.

**The open gets slower by the catalog ask:** `list_equipment_catalog` is on the open line at 957 ms (default, run 1),
1117 ms (default, run 2) and 836 ms (heavy, run 1); the committed row's open line does not hold it (it ended before
that click). The open's total moved 3747 -> 3686 / 14734 ms (default), 1390 -> 1462 / 1660 ms (committed), 8241 ->
9670 / 9278 ms (heavy); the catalog runs beside `load_saved_character`, not after it, so the open's change is not the
catalog's time added (a guess from the overlap on the lines).

### The move at the open: no tab waits for it (criterion part 2; attempt 2, code `a573af0c1ad`)

**Cause, from the code.** The move started on the first Gear visit. Its write `move_equipment_copy` and its reload
`load_saved_character` hold the character-files lock, and so does every data tab's ask (`list_ability_options`,
`list_progression_ledger`): `grep -n 'lock_character_files' apps/desktop/src-tauri/src/character_hub.rs
apps/desktop/src-tauri/src/abilities.rs`. A click on another tab during the move waited for its write and its reload.
The write also changes the saved state, so each tab's kept answer is computed again after it.

**What changed.** The move runs at the sheet's open, inside the load (`oneTimeMoveAtOpen` in
`apps/desktop/src/characterHub/gearOneTimeMove.tsx`, started by `CharacterSheet.tsx`). The sheet shows the loading
note `Loading: putting loose items away…` in place of its tabs until the move's writes and its reload end. So while
the move runs there is no tab to click, and once the tabs show, the move has ended: no click waits for its writes or
its reload. The Gear tab shows the note the open made. A load whose move is saved reads the held list and plans, and
writes nothing. The move's contract is the same code (`runOneTimeMove`): one write per item, a re-read after each, one
reload after the last, a refusal named.

**Measure after.** Log `$HOME/smoke-stc51-e7-9.after3.log` (this host, not in the repo), code `a573af0c1ad`, the
command of this section. Summary `3/3 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)`; `grep -a OVER
<log> | wc -l` prints 0. `move_equipment_copy` is on the open lines only (`grep -a '^TAB-TIMING' <log> | awk -F' [|] '
'$4 ~ /move_equipment_copy/ {print $1, "|", $2}'` prints the committed and heavy `open (Load)`), so no first Gear
visit holds it and the exemption judges every one.

| Row | open before (run 2) | open after | the move on the open line (write + re-read + reload + custom) | first Gear visit after (judged) | second load: open / first Gear |
|---|---:|---:|---:|---:|---|
| default | 14734 (loaded host) | 3451 | none: nothing to move; the check adds `list_held_equipment` 23 ms | 157 | (no second load) |
| committed | 1660 | 3116 | 494 + 3 + 1217 + 6 = 1720 ms | 145 | 272 / 102 |
| heavy | 9278 | 16868 | 2139 + 3 + 7111 + 5 = 9258 ms | 142 | 231 / 116 |

The open gets slower by the move, on a load where it runs: 3116 - 1660 = 1456 ms (committed), 16868 - 9278 = 7590 ms
(heavy), one run each on a dev build. The worst judged click of the run is 777 ms (Traits, default row):
`grep -a '^TAB-TIMING' <log> | awk -F' [|] ' '{match($3,/total [0-9]+/); t=substr($3,RSTART+6,RLENGTH-6)+0; if ($2 !~ /^open/ && t>max) {max=t; w=$1" | "$2}} END{print max, w}'`.

**Reading, stated.** This is the D-74 reading of part (2): the move is load time, like the made-ready work. It is
shown by the test `gearOneTimeMove.test.ts` case 10 (the open's reads, the write and the reload all end before the
sheet shows its tabs; the note is a loading note) and by the timed rows above. It does not make a tab's ask lock-free:
a tab click during the made-ready work that the move's reload starts waits for that work, the gap D-74 accepts.

## The Traits sub-tab's screen work (E7.10, CODEX-513, 2026-12-30)

Target (D-78): the screen work of each Traits click on the default row is under 500 ms. One run per code state on a
shared host: the figures are readings, not a bound; the host's load is beside each.

### Measure before (code `715c91ef716`, origin/tranche-51, E7.11 in it)

Command: `RUN_DESKTOP_LAUNCH_TIMEOUT=3600 RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e7-10 node scripts/ui-smoke/run.mjs --spec tab-timing.json --only tab-timing-default-character --out $HOME/smoke-stc51-e7-10'`,
log `$HOME/smoke-stc51-e7-10.before.log`, `1/1 green`. Load average by `uptime` before the run 9.79, after it 5.51.
`grep -a 'TAB-TIMING tab-timing-default-character | Traits' $HOME/smoke-stc51-e7-10.before.log`:

| Click | Total | Commands | Screen |
|---|---|---|---|
| 1 | 756 ms | 35 ms | 721 ms |
| 2 | 736 ms | 31 ms | 705 ms |
| 3 | 627 ms | 20 ms | 607 ms |

### What the screen does in that time

- **The sheet does not render on the click.** The active sub-tab is state of `AbilitiesTab`
  (`apps/desktop/src/characterHub/AbilitiesTab.tsx` line 17, `useState`), so a sub-tab click renders that bar and
  the one panel it shows; the sheet's panel elements are made once by `CharacterSheet.tsx` and are not made again.
  E7.7's guess of run 7 (the whole sheet renders again) is not the cause (read from the code; the counted test below does not mount the sheet).
- **The panel mounts fresh on each click** (`AbilitiesTab.tsx` line 43, `props.panels[active]`): `TraitsSubTab` and
  `AbilitySubTab` mount, show `Loading traits…`, ask `list_ability_options` (twice: the dev build's React StrictMode
  runs each effect twice, `apps/desktop/src/main.tsx` line 11) and the trait roster (asked once a load, cached by
  `catalogOnce`).
- **The rows.** When the answer comes, `AbilitySubTabView` made one `<li>` with its button for every Available
  option (`apps/desktop/src/characterHub/AbilitySubTab.tsx`, the `props.model.available.map` of the Available list,
  line 84 before the change). On the default character that is **1719 rows** per render (1462 of them qualified):
  `eprintln!` of `listed.options.len()` in the test `abilities::tests::abilities_traits_add_until_the_pool_is_full_then_refuse_and_remove`
  (fixture `tests/fixtures/old-save`, the default row's character), run once on this host and taken out again, log
  `$HOME/stc51-e7-10.measure-count.log`, line `MEASURE traits options 1719 qualified 1462 selected 0`. The view
  renders the list once more when the roster's answer sets `TraitsSubTab`'s state (a new `info`), and StrictMode
  calls each render twice in the dev build. The other sub-tabs on this view (Archetype, Background, Misc) list fewer
  options and cost 66 to 206 ms of screen work in the same run.
- **Counted in a test.** `apps/desktop/src/characterHub/AbilitiesTab.test.ts`, the case "A click on the Traits
  sub-tab, counted": the sheet's real `TraitsSubTab` (exported for it, `e4ccf78d57b`) mounted in `AbilitiesTab` on a
  small DOM in memory, in StrictMode as the dev build runs, with 1719 options as the engine's `list_ability_options`
  answer and the roster answering 5 ms after the list. A `Profiler` around the bar and one around the Traits panel
  count commits; a getter on the first option counts the builds of the list model; `setAttribute('data-qualified')`
  counts the Available rows made. The click prints one `TRAITS-CLICK` line:

  | Code | Commits (bar, Traits panel) | List model builds | Available rows built | Log |
  |---|---|---|---|---|
  | `715c91ef716` + the test case (before) | 3, 3 | 4 | **1719** | `$HOME/stc51-e7-10.red-count.log` |
  | `e4ccf78d57b` (after) | 3, 3 | 4 | **40** | `$HOME/stc51-e7-10.green2.log` |

  Command, both through the door, this host:
  `RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- src/characterHub/AbilitiesTab.test.ts'`
  (the after run adds the typecheck and the other picked test files), then `grep -a TRAITS-CLICK <log>`. The three
  commits are the Loading line, the list's answer and the roster's answer; the four builds are the two commits with
  the list, each called twice by StrictMode. So before the change a Traits click made 1719 rows in one commit and
  rendered them again in two more (each render called twice), and the fix leaves the count of renders as it was and
  cuts the rows made from 1719 to 40. Not covered by the count: the sheet above the bar (the test does not mount
  `CharacterSheet`; that it does not render on the click is read from the code, above), the webview's own layout and
  paint, and an order where the roster answers first (two answers in one tick are batched into one commit: a draft of the
  case with both answers at once read 2 commits, a direct `npx tsx` run with no log kept).
- **Cause, named:** the Available list built a row for every option on every click,
  `apps/desktop/src/characterHub/AbilitySubTab.tsx` (the Available `map`). The test pins it:
  `apps/desktop/src/characterHub/AbilitiesTab.test.ts`, the case "a Traits click builds one batch of its 1000
  Available rows", red at `715c91ef716` with `1000 built`, green after.

### What changed (`3053aafad42`)

`AbilitySubTabView` makes its Available rows 40 at a time, as E7.8 did for the Class Features reference rows: a
marker at the end of the list (`data-more-rows`), watched by an `IntersectionObserver` whose root is the list,
makes the next 40 as the list scrolls near its end. Search, the Qualified filter, the Info pane, Selected and Add
are unchanged; a row past the first 40 shows when the list is scrolled to it or found by the search.

### Measure after (code `3053aafad42`)

Command: the same, with `--only tab-timing-default-character,tab-timing-committed-character,tab-timing-heavy-oracle`,
log `$HOME/smoke-stc51-e7-10.after.log`, summary `3/3 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)`,
three `TAB-LIMIT ... | ok` lines (`grep -a TAB-LIMIT $HOME/smoke-stc51-e7-10.after.log`). Load average by `uptime`
before the run 6.14, after it 11.48. `grep -a 'TAB-TIMING .* | Traits' $HOME/smoke-stc51-e7-10.after.log`:

| Row | Screen per click (after) | Screen per click (before) |
|---|---|---|
| default | 49, 37, 31 ms | 721, 705, 607 ms (`$HOME/smoke-stc51-e7-10.before.log`) |
| committed | 38, 32, 36 ms | 753, 727, 789 ms (`$HOME/smoke-stc51-e7-9.after2.log`); 649, 617, 624 ms (`$HOME/smoke-stc51-e7-9.after3.log`) |
| heavy | 42, 34, 36 ms | 695, 743, 704 ms (`$HOME/smoke-stc51-e7-9.after2.log`); 683, 685, 581 ms (`$HOME/smoke-stc51-e7-9.after3.log`) |

The before figures of the committed and heavy rows are E7.9's runs (code `d065ef91d56` and later; E7.11 changed no
Traits code). On the default row the other sub-tabs of this view fell too: Archetype 78, 78, 66 to 28, 23, 23 ms,
Background 198, 206, 179 to 44, 46, 48 ms, Misc 96, 95, 93 to 29, 27, 29 ms of screen work
(`grep -a 'TAB-TIMING tab-timing-default-character | \(Archetype\|Background\|Misc\)' <log>`). Judged clicks over
1000 ms after: 0 of 156, worst 620 ms (heavy Actions), by the awk of E7.8's headline on
`$HOME/smoke-stc51-e7-10.after.log` (prints `156 0`).
