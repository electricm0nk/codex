# Tab switch timing: click to settled screen, split into command time and screen time

Made by E0.4 (CODEX-443) on 2026-12-27. The operator-sample rows were measured again on 2026-12-28 (attempt 2). E7.1 to E7.7 read it as their "before" measure.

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
  the selected one, no command is pending, no loading note is on screen (a line of its own, at most about 70
  characters, that starts with "Loading" and ends with "…" or "."; since 2f271db8698, before which any "Loading"
  anywhere counted, so a rules text such as "Deed Expert Loading" held the Archetype switch of the second sample (Swashbuckler 10 / Gunslinger 1)), and that still holds after a
  quiet window in which no command started: 1 s, or 15 s on the Gear tab
  (`apps/desktop/scripts/ui-smoke/lib/tabTiming.mjs`, `tabSettled` and `quietBetween`).
- **The Gear tab includes the one-time move.** The first Gear visit puts loose carried items away by itself: one
  `move_equipment_copy` and one re-read (two `load_saved_character`, `load_character_custom`, `list_held_equipment`)
  per item, with no click (`apps/desktop/src/characterHub/gearOneTimeMove.tsx`, STC-49 decisions D-10, D-11). Before
  commit 388c683689e the 1 s window could end before the move began, so the next tab (Spells) was timed with the
  move inside it. That is why the first attempt's sample rows went wrong (CODEX-474). The Gear row now holds the
  15 s window and waits up to 3,600 s, so the move counts as Gear's. Of the committed rows, only heavy-oracle had a
  move (one item), and run 4 already counted it inside Gear. No committed row's Spells switch holds a
  `move_equipment_copy`. Check:
  `grep -h TAB-TIMING <run 3 and run 4 logs> | awk -F' [|] ' '/move_equipment_copy/{print $1, $2}'` prints only
  `tab-timing-heavy-oracle | Gear`.
- **Command time** is the union of the command intervals after the click (two at once count once). A command runs
  from when the webview sent its IPC request to when its answer's body was read
  (`apps/desktop/src/testSupport/uiProbe.ts`, `recordingFetch`), so it holds the engine time, the wait for the main
  thread and the transport.
- **Screen time** is click to settled minus command time: rendering and the screen's own work.
- **Engine time** is the command's body called directly in a release build, on the same committed characters.

What the numbers are not: the screen tests run a dev build at opt-level 2 (`run.mjs`, the `CARGO_PROFILE_DEV_OPT_LEVEL`
line), not the alpha's release build; the probe resolves its snapshots in about 150 ms (its report debounce) and
the settle check adds a quiet wait (1 s, 15 s on Gear) that is not counted. The host was shared with other agents during every run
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

The rows name the samples only by place (`{SAMPLE_1}`, `{SAMPLE_2}`: the sorted `.pcg` files of the folder). By
place, `tab-timing-sample-1` is the second sample (Swashbuckler 10 / Gunslinger 1) and `tab-timing-sample-2` is the
first sample (Skald 8 / Shifter 1). Check: `for f in "$CODEX_TAB_TIMING_SAMPLE_DIR"/*.pcg; do awk -F'|' '/^CLASS:/{sub(/^CLASS:/, "", $1); printf "%s %s, ", $1, $2} END{print ""}' "$f"; done`
(the glob sorts as `samplesIn` does) prints the Swashbuckler 10 / Gunslinger 1 classes first, then Skald 8 / Shifter 1. The first attempt's
version of this table had the two columns the wrong way round.

Runs, all through the door on this host with `CODEX_TAB_TIMING_SAMPLE_DIR` set and `RUN_TESTS_GUESTS=` (attempt 2
of the card; runs 1 to 6 were attempt 1's):

| Run | Commit | Rows | Result |
|---|---|---|---|
| 7 | 388c683689e | sample-1, sample-2 | not run: the 900 s launch budget ran out on a cold build |
| 8 | 388c683689e | sample-1, sample-2 | `1/2 green, 1 red`: sample-2 green (18 of 18); sample-1 red at Archetype, `'Loading' on screen` with no command pending (the archetype text "Deed Expert Loading") |
| 9 | 30c17743189 | sample-1 | stopped by hand at Archetype once the probe's screen text showed the cause |
| 10 | 0398a320db5 | sample-1 | red at Class Features: a line that starts with "Loading" in rules text, no command pending |
| 11 | 2f271db8698 | sample-1 | `PASS tab-timing-sample-1` (18 of 18) |

The commits between run 8 and run 11 change only the settle rule's "Loading" check: it is now looser, and the
timing is the same. The first sample's figures stand from run 8.

| Tab | the first sample (Skald 8 / Shifter 1), run 8 | the second sample (Swashbuckler 10 / Gunslinger 1), run 11 |
|---|---:|---:|
| open (Load) | 116031 = 115841 + 190 | 172389 = 172019 + 370 |
| Defense | 62 = 0 + 62 | 176 = 0 + 176 |
| Gear (with the one-time move) | 245509 = 244985 + 524 | 636671 = 635866 + 805 |
| Spells | 17878 = 17796 + 82 | 39891 = 39714 + 177 |
| Pets | 41 = 0 + 41 | 122 = 0 + 122 |
| Abilities (opens on Feats) | 328 = 240 + 88 | 1203 = 919 + 284 |
| Racial Abilities | 84 = 53 + 31 | 793 = 681 + 112 |
| Traits | 5344 = 4707 + 637 | 11365 = 9972 + 1393 |
| Archetype | 4255 = 4189 + 66 | 10086 = 9883 + 203 |
| Background | 6822 = 6675 + 147 | 16755 = 16194 + 561 |
| Class Features | 45517 = 45294 + 223 | 93682 = 93622 + 60 |
| Misc | 11423 = 11293 + 130 | 23275 = 23048 + 227 |
| Feats | 319 = 265 + 54 | 529 = 413 + 116 |
| Actions | 835 = 639 + 196 | 1451 = 1221 + 230 |
| Custom | 103 = 0 + 103 | 153 = 0 + 153 |
| Biography | 69178 = 68885 + 293 | 117791 = 117271 + 520 |
| Notes | 655 = 0 + 655 | 1037 = 0 + 1037 |
| Weapons | 119 = 0 + 119 | 91 = 0 + 91 |

Sums over the 18 timed switches (the awk in "How to measure" on the run 8 and run 11 logs):

| Row | Total | Command time | Screen time |
|---|---:|---:|---:|
| the first sample (Skald 8 / Shifter 1) | 524,503 | 520,862 (99.3 %) | 3,641 (0.7 %) |
| the second sample (Swashbuckler 10 / Gunslinger 1) | 1,127,460 | 1,120,823 (99.4 %) | 6,637 (0.6 %) |

- **The one-time move is the largest single cost of a first Gear visit to an imported sample:** 3 items on the first
  sample and 4 on the second. Count the `move_equipment_copy` entries of the Gear line:
  `grep TAB-TIMING <log> | awk -F' [|] ' '$2=="Gear"{n=split($4,x,", "); m=0; for(i=1;i<=n;i++) if(x[i] ~ /^move_equipment_copy/) m++; print $1, m}'`.
  Each item costs about 8,200 to 9,000 ms of `move_equipment_copy` plus two `load_saved_character` of about 35,000 to
  39,000 ms each on the first sample (its run 8 Gear line). A later Gear visit has no loose items left to move.
  Whether one item should cost two whole sheet loads is a speed question for E7 (CODEX-474 holds the cause).
- **The split matches the committed rows:** screen time is 0.6 to 0.7 % of click to settled on both samples. Every
  slow tab is slow in its backend commands, and they are the same commands as on the committed rows.
- **No click sends a gear write on a tab switch:** neither sample's Spells line holds a `move_equipment_copy`.
  Check: `grep TAB-TIMING <log> | awk -F' [|] ' '$2=="Spells"' | grep -c move_equipment_copy` prints 0 on both
  logs.

## SHAs on tranche-51

At landing the branch was rebased onto origin/tranche-51. Each attempt-2 SHA above is the pre-rebase one, the commit the runs ran at; on tranche-51 they are 388c683689e = 7c5a837baa2, 30c17743189 = 2c4c2cf209b, 0398a320db5 = 0f289ecf41d, 2f271db8698 = a6eb6a86ad2, and the receipt commits 587994d0e43 and 52376270b19. Check: `git log --oneline origin/tranche-51 | grep -E "7c5a837baa2|a6eb6a86ad2"`.
