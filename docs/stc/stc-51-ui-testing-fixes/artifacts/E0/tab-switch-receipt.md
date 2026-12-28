# Tab switch timing: click to settled screen, split into command time and screen time

Made by E0.4 (CODEX-443) on 2026-12-27. E7.1 to E7.7 read it as their "before" measure.

## How to measure

- Screen run (this host only; it reads the operator samples through a variable):
  `CODEX_TAB_TIMING_SAMPLE_DIR=$HOME/workspace/outbox/codex/samples RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-e0-4 node scripts/ui-smoke/run.mjs --spec tab-timing.json --out $HOME/smoke-stc51-e0-4'`
  (`--only <row ids>` for a subset). Each timed tab prints one line,
  `TAB-TIMING <row> | <tab> | total <ms> = commands <ms> + screen <ms> | <each command and its ms>`, and the row's
  `results.json` entry carries the same figures under `timings`.
- Engine time (no window, no command transport):
  `scripts/run_tests.sh -- cargo test --release --locked --manifest-path apps/desktop/src-tauri/Cargo.toml tab_command_timing -- --ignored --nocapture`.
  It prints `ENGINE <character> | <tab> | <command> | first <ms> ms, again <ms> ms`.
- Re-derive a row's sums from a saved run log:
  `grep TAB-TIMING <log> | awk -F' [|] ' '{r=$1; split($3,a," "); t[r]+=a[2]; c[r]+=a[6]; s[r]+=a[10]} END{for(r in t) print r, t[r], c[r], s[r]}'`.

What the numbers are:

- **Click to settled** starts when the webview ran the click (the probe's `lastCommand.at`) and ends at the later of
  the last DOM mutation and the last end of a backend command that ran after the click. Settled means: the tab is
  the selected one, no command is pending, no "Loading" text is on screen, and that still holds 1 s later
  (`apps/desktop/scripts/ui-smoke/lib/tabTiming.mjs`).
- **Command time** is the union of the command intervals after the click (two at once count once). A command runs
  from when the webview sent its IPC request to when its answer's body was read
  (`apps/desktop/src/testSupport/uiProbe.ts`, `recordingFetch`), so it holds the engine time, the wait for the main
  thread and the transport.
- **Screen time** is click to settled minus command time: rendering and the screen's own work.
- **Engine time** is the command's body called directly in a release build, on the same committed characters.

What the numbers are not: the screen tests run a dev build at opt-level 2 (`run.mjs`, the `CARGO_PROFILE_DEV_OPT_LEVEL`
line), not the alpha's release build; the probe resolves its snapshots in about 150 ms (its report debounce) and
the settle check adds a 1 s quiet wait that is not counted. The host was shared with other agents during every run
(load average 13 to 40, `uptime` at the run times), so the absolute figures are this host's under load and promise
nothing for the operator's alpha. The shares below are the finding; the absolute numbers are the "before" to compare
against on the same host.

## The heavy character

`for f in tests/fixtures/pcg_characters/*/*.pcg; do awk -F'|' -v f="$f" '/^CLASS:/{for(i=1;i<=NF;i++) if($i ~ /^LEVEL:/){split($i,a,":"); s+=a[2]} c++} END{if(c>1) print s, c, f}' "$f"; done | sort -rn | head -4`
prints rogue (19 levels, 2 classes), paladin (17, 2), drizzt_dourden (16, 3), oracle (13, 3). Of the two the card names,
**oracle is the slower to load**: open 187,489 ms against rogue's 156,087 ms on the screen, and `load_saved_character`
60,476 ms against 51,701 ms in the engine run below. E7.7 uses `tab-timing-heavy-oracle`.

## Screen run: click to settled = command time + screen time (ms)

Rows: `tab-timing-committed-character` ran at commit ad03151aa98 (log of run 3); `tab-timing-default-character`,
`tab-timing-heavy-rogue` and `tab-timing-heavy-oracle` ran at 7e090beb790 (run 4). The commits between them change
only the waits (how long a step may take), not what is measured. All green. Second visits (Feats after the
Abilities sub-tabs) are rows of their own.

| Tab | default-character | committed-character | heavy-rogue | heavy-oracle |
|---|---:|---:|---:|---:|
| open (Load) | 402220 = 401266 + 954 | 52356 = 52251 + 105 | 156087 = 155949 + 138 | 187489 = 187382 + 107 |
| Defense | 347 = 0 + 347 | 164 = 0 + 164 | 78 = 0 + 78 | 69 = 0 + 69 |
| Gear | 91959 = 91211 + 748 | 58184 = 58138 + 46 | 419 = 17 + 402 | 134821 = 134488 + 333 |
| Spells | 11233 = 11062 + 171 | 44183 = 44179 + 4 | 46521 = 46477 + 44 | 44451 = 44394 + 57 |
| Pets | 74 = 0 + 74 | 74 = 0 + 74 | 61 = 0 + 61 | 35 = 0 + 35 |
| Abilities (opens on Feats) | 878 = 672 + 206 | 478 = 323 + 155 | 402 = 286 + 116 | 381 = 287 + 94 |
| Racial Abilities | 1173 = 1113 + 60 | 476 = 421 + 55 | 81 = 55 + 26 | 107 = 75 + 32 |
| Traits | 5233 = 4191 + 1042 | 3887 = 2841 + 1046 | 8347 = 7601 + 746 | 9386 = 8639 + 747 |
| Archetype | 4328 = 4165 + 163 | 2876 = 2802 + 74 | 7352 = 7283 + 69 | 7763 = 7682 + 81 |
| Background | 5474 = 5099 + 375 | 3478 = 3240 + 238 | 9842 = 9616 + 226 | 12561 = 12392 + 169 |
| Class Features | 35296 = 34699 + 597 | 53017 = 52422 + 595 | 115472 = 115027 + 445 | 114307 = 113360 + 947 |
| Misc | 10948 = 10697 + 251 | 8057 = 7821 + 236 | 22930 = 22781 + 149 | 28800 = 28605 + 195 |
| Feats | 483 = 402 + 81 | 633 = 531 + 102 | 412 = 336 + 76 | 493 = 394 + 99 |
| Actions | 2200 = 1789 + 411 | 1155 = 935 + 220 | 1442 = 1209 + 233 | 1829 = 1507 + 322 |
| Custom | 383 = 0 + 383 | 59 = 0 + 59 | 66 = 0 + 66 | 81 = 0 + 81 |
| Biography | 56972 = 56527 + 445 | 43343 = 43080 + 263 | 102014 = 101839 + 175 | 146790 = 146699 + 91 |
| Notes | 330 = 0 + 330 | 616 = 0 + 616 | 396 = 0 + 396 | 579 = 0 + 579 |
| Weapons | 85 = 0 + 85 | 75 = 0 + 75 | 81 = 0 + 81 | 76 = 0 + 76 |

Sums over the 18 timed switches of each row (the awk above on the run 3 and run 4 logs):

| Row | Total | Command time | Screen time |
|---|---:|---:|---:|
| default-character | 629,616 | 622,893 (98.9 %) | 6,723 (1.1 %) |
| committed-character (fighter) | 273,111 | 268,984 (98.5 %) | 4,127 (1.5 %) |
| heavy-rogue | 472,003 | 468,476 (99.3 %) | 3,527 (0.7 %) |
| heavy-oracle | 690,018 | 685,904 (99.4 %) | 4,114 (0.6 %) |

## Engine run: release profile, same committed characters (ms)

Ran on this host through the door at commit 47478b2d4bd (`ENGINE build: release`; 1 passed, 2,201.96 s). The leased
run on the test guest ran the fighter and the rogue and then lost its connection (twice; CODEX-473); its fighter
figures, on an unloaded machine, are about one seventh of this host's: `load_saved_character` 4,235 ms,
`list_equipment_catalog` 4,073 ms, `list_progression_ledger` 5,474 ms, `list_ability_options (class_features)`
5,075 ms, `load_rest_text` 4,665 ms.

| Tab | Command | fighter first / again | rogue first / again | oracle first / again |
|---|---|---:|---:|---:|
| import | converter + import_pcg_json | 179087 / - | 117841 / - | 132916 / - |
| open (Load) | load_saved_character | 29247 / 29762 | 51701 / 52316 | 60476 / 57370 |
| Gear | list_held_equipment | 2 / 1 | 3 / 2 | 2 / 1 |
| Gear | list_equipment_catalog | 63847 / 57488 | 50975 / 46061 | 49805 / 55539 |
| Spells | list_spells | 2082 / 1243 | 1110 / 1014 | 1223 / 1292 |
| Spells | list_class_spell_levels (0 classes) | 0 / 0 | 0 / 0 | 0 / 0 |
| Spells | list_progression_ledger | 29870 / 29224 | 40246 / 42055 | 64521 / 48249 |
| Abilities: Feats | list_feats_for_character | 2888 / 3114 | 4015 / 4330 | 8573 / 8736 |
| Abilities: Racial Abilities | list_ability_options (racial_abilities) | 568 / 78 | 16 / 15 | 23 / 22 |
| Abilities: Traits | list_ability_options (traits) | 1388 / 1410 | 3613 / 3860 | 4103 / 4216 |
| Abilities: Archetype | list_ability_options (archetype) | 1594 / 1582 | 3524 / 3326 | 4146 / 3933 |
| Abilities: Background | list_ability_options (background) | 4133 / 4070 | 10140 / 11394 | 11940 / 13497 |
| Abilities: Class Features | list_ability_options (class_features) | 26594 / 25648 | 52585 / 49499 | 53256 / 51210 |
| Abilities: Class Features | list_ability_options (favored_class) | 930 / 1027 | 3094 / 3183 | 3521 / 3292 |
| Abilities: Misc | list_ability_options (misc) | 4214 / 3752 | 10294 / 10680 | 11547 / 11684 |
| Abilities: Traits | list_available_character_traits | 0 / 0 | 0 / 0 | 0 / 0 |
| Actions | list_class_feature_descriptions | 2496 / 23 | 57 / 37 | 26 / 24 |
| Actions | list_class_feature_feat_bridge_descriptions | 2407 / 1 | 3 / 2 | 2 / 1 |
| Biography | load_rest_text | 21077 / 31804 | 45089 / 40115 | 59163 / 108057 |

## The split: engine, command transport, screen

- **Screen: 0.6 % to 1.5 % of click to settled** on every measured row (table above). No tab is slow on the screen
  side; the largest screen time of one switch is 1,046 ms (fighter, Traits).
- **Command time: 98.5 % to 99.4 %.** Every slow tab is slow in its backend commands: the open (`load_saved_character`
  and the six reads beside it), Gear (`list_equipment_catalog`), Spells (`list_progression_ledger`), Class Features
  (`list_ability_options (class_features)`), Misc and Background, and Biography (`load_rest_text`).
- **Engine inside command time:** the release engine run gives the same commands, on the same characters, in the
  same order of size: for the fighter the open is 29,247 ms engine of 52,251 ms command, Gear 63,849 of 58,138,
  Spells 31,952 of 44,179, Class Features 27,524 of 52,422, Biography 21,077 of 43,080. The two runs were at
  different times under different host load, so this is an estimate, not a subtraction: on these tabs the engine is
  roughly half or more of the command time.
- **Command transport, mostly a wait for the main thread:** the rest of the command time. The open shows it plainly:
  commands whose engine work is near zero (`load_character_portrait`, `load_character_money`, `load_character_custom`)
  each took about 35,000 ms on the committed character, the same as the heavy `list_class_facts` beside them; they
  ended together because they waited behind each other. A guess, not proven here: the sync commands run one at a
  time on the main thread (E7.4's subject), so a cheap command pays for every heavy one sent before it.
- Kept once per app run already: `list_class_feature_descriptions` and its bridge list (first 2,496 / 2,407 ms, again
  23 / 1 ms). Not kept: `list_equipment_catalog` and `list_spells` cost the same on every call (E7.3's subject).

## Operator samples (this host only)

Run 6 at commit 2bf07ca19d5 (`--only tab-timing-sample-1,tab-timing-sample-2`, `CODEX_TAB_TIMING_SAMPLE_DIR` set):
`1/2 green, 1 red`. The rows name the samples only by place (`{SAMPLE_1}`, `{SAMPLE_2}`: the sorted `.pcg` files of the
folder).

| Tab | the first sample (Skald 8 / Shifter 1) | the second sample (Swashbuckler 10 / Gunslinger 1) |
|---|---:|---:|
| open (Load) | 188708 = 188331 + 377 | 127187 = 126958 + 229 |
| Defense | 174 = 0 + 174 | 62 = 0 + 62 |
| Gear | 113178 = 113097 + 81 | 254 = 27 + 227 |
| Spells | not measured: CODEX-474 | 252100 = 252088 + 12 |
| Pets | not measured: CODEX-474 | 55 = 0 + 55 |
| Abilities (opens on Feats) | not measured: CODEX-474 | 427 = 329 + 98 |
| Racial Abilities | not measured: CODEX-474 | 560 = 519 + 41 |
| Traits | not measured: CODEX-474 | 5660 = 4937 + 723 |
| Archetype | not measured: CODEX-474 | 4878 = 4808 + 70 |
| Background | not measured: CODEX-474 | 7033 = 6811 + 222 |
| Class Features | not measured: CODEX-474 | 46261 = 46054 + 207 |
| Misc | not measured: CODEX-474 | 11500 = 11389 + 111 |
| Feats | not measured: CODEX-474 | 332 = 280 + 52 |
| Actions | not measured: CODEX-474 | 851 = 687 + 164 |
| Custom | not measured: CODEX-474 | 91 = 0 + 91 |
| Biography | not measured: CODEX-474 | 73080 = 72745 + 335 |
| Notes | not measured: CODEX-474 | 1005 = 0 + 1005 |
| Weapons | not measured: CODEX-474 | 164 = 0 + 164 |

- **The second sample:** all 18 switches measured; screen time is again under 2 % of every switch over 10 s. Its Spells
  switch (252,100 ms) is not a Spells cost: its record holds three rounds of `move_equipment_copy`, two
  `load_saved_character`, `load_character_custom` and `list_held_equipment`, the first `move_equipment_copy` started
  before the click (while Gear showed). No click sends a gear write there; filed as CODEX-474.
- **The first sample:** the open, Defense and Gear are measured. Its Spells switch did not settle within 600 s with
  `move_equipment_copy` still pending (runs 4 and 6), so the 15 switches from Spells to Weapons are not measured.
  A guess: the same write loop without an end (CODEX-474). Until it is fixed this row cannot time those tabs.
