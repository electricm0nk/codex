# STC-47 tail: closing triage of run 5 and its close-out, and the STC-48 row list

Branch `stc47/batch1`, head `3dc9117b4c` (equal to `origin/stc47/batch1`: `git rev-parse HEAD origin/stc47/batch1`).
No code was changed, nothing was re-pinned, no cargo was run. `git status --porcelain | wc -l` printed 0 before and
after. Read-only Python checks wrote only to the scratchpad. No retro event was written (one correction is a candidate,
see the notes under section 0).

**Rulings in force on this branch:** decisions §7.11, §7.13, D-41, D-51 to D-53. **§7.14 is not on this branch.**
`origin/tranche-47` `c7dbe3360e` adds §7.14 (operator, 2026-12-13): every remaining issue may move to STC-48,
including a check outside the suite that exits non-zero and a UI smoke row not run. `git merge-base --is-ancestor
origin/tranche-47 HEAD` exits 1 (not merged). Section 3 reads the board under §7.13, as briefed. It marks each card
that §7.14 would let move.

Shorthand (run from the `stc47-batch1` tree root):

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
P=docs/stc/stc-47-pcgen-import/artifacts/epic_0
M=docs/stc/stc-47-pcgen-import/artifacts/tail/after-run-5-mechanism-counts.tsv
L=scripts/oracle_harness/pcg_import_parity
T=/home/ubuntu/cargo-target/stc47-handoff/tail
FAILED() { awk '/^     Running /{r=$2" "$3} /^test .* \.\.\. FAILED$/{print r"\t"$2}' "$@"; }
LEFT() { awk -F'\t' -v id=$1 'FILENAME~/mechanisms/{if(FNR>1&&$2==id)m[$1]=1;next} FILENAME~/difference-table/{if(FNR>1&&($5 in m))k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' $P/e0.3/mechanisms.tsv $D tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'; }
git show 136a666f8e:$D > old.tsv     # the run-4 table (504 rows)
eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet | grep ^export)"
```

## 0. Headline

| Figure | Value | Command |
|---|---|---|
| Stages green at one head | **53 of 53 at `3dc9117b4c`, by carry-forward, not by one run.** 8 stages ran at `3dc9117b4c`; the other 45 ran green at `136a666f8e`. Between the two heads only docs and the floors file changed | `grep -a -E '^    (PASS\|FAIL)' $T/integ/verify-text.log $T/closeout/text.log`; `git diff --name-only 136a666f8e 3dc9117b4c` (7 files: 6 under `docs/stc/stc-47-pcgen-import/artifacts/`, plus `scripts/verify-baselines.env`) |
| Failed tests | **0** in run 5 | `for f in $T/verify-logs/*.log; do FAILED $f; done \| awk 'END{print NR}'` -> 0; `cat $T/verify-logs/*.log \| awk '/test result: FAILED/{f++} /test result:/{t++} END{print f+0, t}'` -> `0 439` |
| Re-pinned floors | root-lib 3416, root-full 7103, ingest-full 1936, ingest binaries 177, desktop 1700. I re-derived all five | `cd $T/verify-logs && awk '/^test result:/{for(i=1;i<=NF;i++) if($(i+1) ~ /^passed/) s+=$i} END{print s}' <stage>.log`; `awk '/^     Running /' ingest-full.log \| awk 'END{print NR}'` -> 177 |
| Difference rows | 504 -> **436** (-68) | `awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' $M` -> `504 436`; `cat tests/fixtures/pcg_characters/difference-count.txt` -> 436 |
| Table check | `436 rows, 31 mechanisms, 14 cards: OK` | `python3 scripts/oracle_harness/check_difference_table.py $D --lists tests/fixtures/pcg_characters --mechanisms $P/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md --counts` |
| Row fates (by build and field against `old.tsv`) | 68 gone, 0 into the ledger, 0 new, 2 changed value, 436 still open | section 2.1 |
| Ruled ledger rows | 189 (sheet 177, import 12), unchanged since run 4. 0 lack a citation. G1 clause prints 0 | section 2.3 |
| Board | 19 of 59 complete; 40 todo | `awk -F'\|' '$2~/[A-Z]/&&$2!~/ID/{gsub(/ /,"",$5);s[$5]++} END{for(k in s)print k,s[k]}' docs/stc/stc-47-pcgen-import/kanban.md` |
| Board verdict (section 3) | (a) complete: **13**; (b) moved: **14** cards, 436 rows; (c) cannot close: **13** (5 for a run not done, 8 closure cards) | section 3 |
| STC-48 epic | 7 file packets R1-R7 (436 rows) + R8 (61 names, D-51) + R9 (4 review findings) + R10 (what is left over) | section 4 |

Notes on the inputs:

- **Correction: 68 rows closed, not 70.** Integration report 5 §1 says "The 70 closed rows leave the table". Merge-tail
  §3 says "70 listed rows | gone" and pf_Rogue 24. The table join gives 68 gone and 2 changed: pf_Rogue 22, summoner
  16, brawler 10, fighter 10, skald 10. Also 504 - 436 = 68, and the sheet list went from 352 to 284, which is 68.
  "70" counts the 2 changed pf_Rogue Disable Device lines as closed rows, but they are still in the table. This is a
  candidate retro `correction`. I did not log it.
- **No tail review artifact exists.** `find /home/ubuntu/cargo-target/stc47-handoff -maxdepth 2 -iname '*review*'`
  finds review files for batches 1 to 4 only. Card R10 therefore covers what the close-out and the merge-tail report
  left.
- **Review 4 status after the tail.** These are fixed on this branch: R4-1, R4-2, R4-3 (`81eb29800c`), R4-4, R4-6 (with t-A, merge-tail §1),
  R4-7 (`72951f4e74`, `sheet_rule_catalog.rs`), R4-8 and R4-9 (`83058e1373`, name guard and door heartbeat). Still
  open: **R4-5, R4-10, R4-11, R4-12**. `git log 2373ca0e61..HEAD` touches none of the files these four name
  (`spell_use.rs:171`, `character_hub.rs:2018` only at Create, `feat_skill_bonus_sheet_rules.rs:134` `shortcut:`,
  `rules_core_equipment_record_via_converter.rs:403-405`).

## 1. Is every stage green at one head?

**Yes, at `3dc9117b4c`, but by carry-forward.** No single run passed all 53 stages. Run 5 passed 52 at `136a666f8e`
and failed `preflight-disk` (guest test-01 had 14G free; the floor is 20G). The close-out freed 30G on the guest and
reran 8 stages at `3dc9117b4c`. The 45 stages that were not rerun compile and run code that did not change. The only
non-doc change, `scripts/verify-baselines.env`, raises five floors to equal the counts run 5 measured. `check_floor` in
`scripts/verify.sh` (around line 353) fails only when `actual < baseline`, so those stages pass at the new floors by
arithmetic. That pass is not measured. No stage reads the changed docs
(`grep -n 'difference-table\|mechanisms.tsv\|populations.tsv' scripts/verify.sh` -> 0 lines).

| Stage(s) | Result | Head | Command (log) |
|---|---|---|---|
| preflight-disk | FAIL, 14G free, 82% | 136a666f8e | run 5: `$T/integ/verify.sh` = `bash scripts/verify.sh --local --full` through the door, test-01 (`$T/integ/verify-text.log`, `FAILED: 1 preflight-disk`) |
| preflight-disk | FAIL, before the disk was freed | 3dc9117b4c | `$T/closeout/rerun.sh pf1 preflight-disk` (`$T/closeout/pf1.log`) |
| preflight-disk | **PASS** | 3dc9117b4c | `$T/closeout/rerun.sh pf2 preflight-disk` (`pf2.log` line 1: `running on guest test-01 at 3dc9117b4c...`; `VERIFY EXIT=0`) |
| preflight-disk, package-name-guard, name-terms (0 hits), doc-links (0 broken), test-inventory (1419 = 1419), pi-sweep, declared-pi-audit, pcgen-residue-gate | **PASS, 8 of 8** | 3dc9117b4c | `$T/closeout/rerun.sh text <8 stages>` (`$T/closeout/text.log`: `passed: 8`, `VERIFY EXIT=0`) |
| The other 45: preflight-oracle and the selftests, slow-list-check, missing-engine-tables, corpus-bundle, tauri-resources-tracked, crate-wall, token-coverage, root-lib 3416, root-full 7103, ingest-full 1936, packs-full, desktop 1700, slow (root 100/100, desktop 280/280), corpus-sweep, sheet-rules-check, sf-sheet-rules-check, rules-schema-check, corpus-trap-audit, supersession-gate, frontend-install, frontend-test, frontend-typecheck, clippy (0/0/0), class-dump, class-census | **PASS** | 136a666f8e | run 5 (`$T/integ/verify-text.log` `passed: 52` line, minus the 7 text stages above) |

**Every failed test left:** none. Run 5 has 0 `FAILED` test lines (headline). Run 4's red test,
`every_skill_bonus_feat_is_counted`, passes in run 5 (`cat $T/verify-logs/*.log | grep -c 'every_skill_bonus_feat_is_counted ... ok'` -> 1).

Outside the suite (close-out §4; I reran the ones that need no cargo):

| Check | Result | Who ran it |
|---|---|---|
| `python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox` | exit 0 | me, and the close-out |
| `python3 scripts/book_census.py --check` | exit 0 | me |
| `python3 -I scripts/equipment_name_census.py --out-dir <scratch> --check` | exit 0. `list (a): 0 rows of 8468`; list (b) `in our data, not matched=0`, `in our data, matched to its base=0` | me, and the close-out |
| `python3 -m unittest scripts/tests/test_equipment_name_census.py` | OK | me (close-out: 10 tests) |
| `python3 -I scripts/pcg_line_census.py --check` | exit 0, `custom-wrong=0`, `sample_files=not read` | me |
| `python3 -I scripts/oracle_harness/monster_class_census.py --check --tsv $P/monster-kit-classes.tsv` | exit 0 (oracle present) | me |
| `git diff origin/develop...HEAD \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes` | 742213 lines, 0 hits | me, and the close-out |
| `rules_tables_package --check`, `gen_settled_corpus --check` (cargo bins) | PASS: tables=299; records=9389, drifted=0 | close-out only (`$T/closeout/bins.log`) |
| UI smoke `import-errors-section`, `import-report-decline`, `load-restore-starter-characters` | **NOT RUN**: guest test-01 has no Xvfb | close-out (`$T/closeout/smoke.log`) |

## 2. The difference table after run 5

### 2.1 Rows left per mechanism, closure apart from relabels

Per mechanism: `awk -F'\t' 'FNR>1{n[$5]++} END{for(k in n)print n[k]"\t"k}' $D | sort -rn` (equals column 3 of `$M`).
Fates: `awk -F'\t' 'FILENAME==ARGV[1]{if(FNR>1)n[$1"\t"$2]=$5;next} FILENAME==ARGV[2]{if(FNR>1)r[$1"\t"$2]=1;next} FNR>1{k=$1"\t"$2; f=(k in n)?(n[k]==$5?"same":"->"n[k]):((k in r)?"ruled":"gone"); print f}' $D $L/explained_desktop.tsv old.tsv | sort | uniq -c`
-> `68 gone`, `436 same`. New rows: `awk -F'\t' 'NR==FNR{if(FNR>1)o[$1"\t"$2]=1;next} FNR>1&&!(($1"\t"$2) in o)' old.tsv $D | awk 'END{print NR}'` -> 0.

| Mechanism | Card | Run 4 | Run 5 | Real closure | Relabel |
|---|---|---|---|---|---|
| creature-race-not-on-the-sheet | E4.13l1 | 100 | 100 | 0 | 0 |
| drone-values-not-on-the-import | E4.13l2 | 59 | 59 | 0 | 0 |
| gear-weight-not-read | E4.13e | 57 | 57 | 0 | 0 |
| special-ability-no-engine-row | E4.13g | 53 | 53 | 0 | 0 |
| load-and-carried-weight-no-engine-row | E4.13e | 32 | 32 | 0 | 0 |
| weapon-attack-total | E4.13f | 21 | 21 | 0 | 0 |
| skill-parts-no-engine-row | E4.13b | 49 | 19 | 30 | 0 |
| weapon-with-no-codex-row | E4.13o | 10 | 10 | 0 | 0 |
| natural-attack-as-a-gear-line | E4.13 | 8 | 8 | 0 | 0 |
| armour-check-penalty | E4.13d | 21 | 7 | 14 | 0 |
| per-spell-numbers-no-engine-row | E4.13h | 7 | 7 | 0 | 0 |
| casting-total-unattributed | E4.13 | 6 | 6 | 0 | 0 |
| spell-only-codex-holds | E4.13h | 6 | 6 | 0 | 0 |
| weapon-damage-ability | E4.13o | 6 | 6 | 0 | 0 |
| feat-only-codex-holds | E4.13g | 5 | 5 | 0 | 0 |
| SF ability names (`*-ability-names`) | E4.13m | 5 | 5 | 0 | 0 |
| feat-target-not-resolved | E4.13g | 4 | 4 | 0 | 0 |
| worn-item-skill-bonus | E4.13j | 19 | 3 | 16 | 0 |
| armour-class-dexterity-part | (left `mechanisms.tsv`) | 4 | 0 | 4 | 0 |
| natural-armour-bonus, armour-or-shield-bonus-of-an-item, class-granted-bonus-feats, class-speed-bonus, feat-target-only-codex-holds | j, d, g, k, g | 3 each | 3 each | 0 | 0 |
| armour-and-shield-lines-no-engine-row | E4.13d | 6 | 2 | 4 | 0 |
| casting-no-engine-row, class-spell-not-imported, SF bulk and credits, thrown-weapon-line | h, h, m, E4.13 | 2 each | 2 each | 0 | 0 |
| armour-or-load-slows-speed, item-granted-skill-ranks, psionic-manifesting-numbers | d, j, q | 1 each | 1 each | 0 | 0 |
| **Total** | | **504** | **436** | **68** | **0** |

**All 68 are real closure.** None went into a ledger (`cmp <(git show 2373ca0e61:$L/explained_desktop.tsv) $L/explained_desktop.tsv` is equal). None were renamed: the fate join has no `->` line. The cause is one: R4-1, one carried load for the whole sheet (`81eb29800c`, re-pinned in `136a666f8e`). Gone by build:
`awk -F'\t' 'NR==FNR{if(FNR>1)n[$1"\t"$2]=1;next} FNR>1&&!(($1"\t"$2) in n){print $1}' $D old.tsv | sort | uniq -c`
gives pf_Rogue 22, summoner 16, brawler 10, fighter 10, skald 10. Triage-4 §2.2 named up to 84 rows of this cause. 68
closed. The rest: oracle's 16 load rows follow its gear weights (they now sit in packet R2). The pf_Rogue Disable Device
pair changed 29/24 -> 29/27 and 11/6 -> 11/9. The -3 is gone and a -2 is left. Codex is the lower side, so Codex
misses a +2 (`awk -F'\t' '$1=="pf_Rogue" && $2~/disabledevice/' $D`). The mechanism text names masterwork tools.

**New rows: 0. Changed rows: 2** (the Disable Device pair above). No mechanism grew.

### 2.2 Where the old load rows now sit

`awk -F'\t' '($5~/skill-parts|worn-item|armour-check|armour-and-shield/)' $D | cut -f1,2,5`: oracle 16 (follows its
gear weights; triage-4 §2.2), bard and skald Knowledge parts 8, pf_Rogue Knowledge Geography rank 1 (12/1, the
headband), cryptic and gunslinger Perception 4 (Codex 3 higher: the Falcon's Aim pair), pf_Rogue Disable Device 2.

### 2.3 Ruled rows

`python3 -I $L/ruled_rows.py --check` -> `explained_desktop.tsv: 177`, `explained.tsv: 12`, exit 0. No row lacks a
citation: `awk -F'\t' 'FNR>1 && ($6=="" || $6 !~ /(Q-[A-Z0-9.-]+|answer [0-9]+)/)' $L/explained*.tsv | awk 'END{print NR}'`
-> 0. The G1 / E4.13n5 clause (epic-breakdown, E4.13n5 Acceptance) -> 0. Integration report 5 §1 found both ledgers
byte-equal to a fresh `ruled_rows.py --table ... --stale` run.

## 3. The board: the 40 cards not complete

The rule on this branch: §7.11 marks a card complete when its mechanisms have 0 rows or only ruled rows and the suite
is green. §7.13 lets a card with rows left close as "moved". A red test, a high review finding, and the closure cards
do not move. The suite is green at `3dc9117b4c` (section 1). `moved` is not in the board's status words (`kanban.md`
header). The lead picks how to write it: for example `complete` plus a `moved: STC-48 R<n>` note in the receipt
column. The script that dispatches E4.13n5, E4.13 and E4.MC reads `complete` on their dependencies.

Rows per card: `awk -F'\t' 'NR==FNR{if(FNR>1)c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n)print k"\t"n[k]}' $P/e0.3/mechanisms.tsv $D | sort`.
`LEFT <id>` (epic-breakdown line 1604; shorthand above) gives the same numbers for every E4.13 card.

### 3.1 (a) Complete: 0 rows, acceptance met on this branch

| Card | Rows (`LEFT`) | Acceptance evidence |
|---|---|---|
| E4.13c | 0 | row-only acceptance |
| E4.13n1 | 0 | 0 rows, no ledger row. `the_sheet_melee_and_ranged_lines_are_base_attack_ability_and_size_per_iterative_attack` and `iterative_attacks_follow_the_base_attack_bonus_*` ok in run 5 (`grep` over `$T/verify-logs/*.log`). I did not find the print test by name: `git grep -l -i iterative apps/desktop/src-tauri/src/print/` lists `core.rs`, `gear.rs`, `print_pf_blocks.rs`. The closing commit names it |
| E4.13p | 0 | `test "$(LEFT E4.13p)" = 0 && echo E4_13p_OK` -> `E4_13p_OK` |
| E4.13i | 0 | row-only acceptance |
| E4.13n4 | 0 | the trait's blacklist row exists (`grep -c -i 'chance savior' docs/governance/ogl-pi-blacklist.md` -> 1). `chance_savior_contributes_two_initiative` ok in run 5 |
| E4.13n2 | 0 | `an_old_save_with_ranks_on_one_perform_skill_loads_onto_one_specialty` ok in run 5. Its receipt still says `partial`; the closing commit updates it |
| E4.13n5 | 0 | G1 clause -> 0. Its six Q mechanisms have 0 open rows. It depends on E4.13d, f, h, j, which close as moved, so it is set in the same commit as they are |
| E4.8 | 0 | `equipment_name_census.py --check` exit 0, `matched to its base=0`. Unittest OK. No `item-kept-not-carried` row in `$D`. Both comparison tests pass in run 5 |
| E4.11 | 0 | onboarding check exit 0 (D-52). `book_census.py --check` exit 0. `the_two_new_books_items_resolve` ok. Stage `corpus-bundle` PASS in run 5 |
| E5.1 | — | `a_monster_race_holds_its_racial_hit_dice_as_class_levels ... ok` (run 5). The receipt's remainder (a screen read, and a smoke row the acceptance does not name) is outside the one-command acceptance. The closing commit updates the receipt |
| E5.2 | — | the E5.2 awk prints 10; `a_spell_past_the_known_count_of_a_tabled_caster` and `a_monster_class_is_refused_to_a_race_its_prerace_does_not_name` ok |
| E5.3 | — | `grep -c 'waits on the operator' apps/desktop/src-tauri/src/pf1_adapter.rs` -> 0; `tabled_caster` 11 ok |
| E5.4 | — | `a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level ... ok` (ingest-full, run 5) |

### 3.2 (b) Moved under §7.13: rows left, with the STC-48 packet that owns them

Command for each card: `LEFT <id>`. Owner files and packet are in section 4.

| Card | Rows | Mechanisms (rows) | STC-48 packet |
|---|---|---|---|
| E4.13l1 | 100 | creature-race-not-on-the-sheet 100 | R7 |
| E4.13e | 89 | gear-weight-not-read 57 (SF 23 -> R4, rest 34 -> R2), load-and-carried-weight 32 | R2, R4 |
| E4.13g | 68 | special-ability 53, feat-only 5, feat-target-not-resolved 4, feat-target-only 3, class-granted-bonus-feats 3 | R2 (56), R3 (12) |
| E4.13l2 | 59 | drone-values-not-on-the-import 59 | R3 |
| E4.13f | 21 | weapon-attack-total 21 | R1 |
| E4.13b | 19 | skill-parts 19 (oracle load 7 -> R2, Knowledge 9 -> R6, Perception misc 2 -> R4, Disable Device misc 1 -> R1) | R1, R2, R4, R6 |
| E4.13h | 17 | per-spell 7, spell-only 6, casting-no-engine-row 2, class-spell-not-imported 2 | R5 (9), R3 (6), R2 (2) |
| E4.13 (own rows) | 16 | natural-attack-as-a-gear-line 8, casting-total-unattributed 6, thrown-weapon-line 2 | R7, R5, R1 |
| E4.13o | 16 | weapon-with-no-codex-row 10 (skald 8 -> R4, alchemist 2 -> R1), weapon-damage-ability 6 | R1, R4 |
| E4.13d | 13 | armour-check-penalty 7, armour-or-shield-bonus 3, armour-and-shield-lines 2, armour-or-load-slows 1 | R2 (9), R1 (3), R6 (1) |
| E4.13j | 7 | worn-item-skill-bonus 3, natural-armour-bonus 3, item-granted-skill-ranks 1 | R4 (2), R1 (4), R6 (1) |
| E4.13m | 7 | SF ability names 5, SF bulk and credits 2 | R3 |
| E4.13k | 3 | class-speed-bonus 3 | R6 |
| E4.13q | 1 | psionic-manifesting-numbers 1 | R5 |
| **Total** | **436** | | |

E4.13's acceptance clause "the committed count is 0" cannot be met. Under §7.13 the card closes as moved with
436 in `difference-count.txt`.

### 3.3 (c) Cannot close, with the exact thing missing

| Card | What is missing | Moves under §7.14? |
|---|---|---|
| E4.4 | The UI smoke row `import-errors-section` was not run: guest test-01 has no Xvfb (`$T/closeout/smoke.log`: `Xvfb did not come up`). The `CODEX_SAMPLE_DIR` part (`pcg_sample_dir_import::every`) was not run, because there is no sample folder on this box (`CODEX_SAMPLE_DIR` unset). The cargo part passed: `every_committed_character_imports_with_no_import_errors` ok | yes |
| E4.5 | UI smoke rows `import-errors-section` and `import-report-decline` were not run (no Xvfb). `import_report_` 6 ok | yes |
| E4.6 | The local 38-sample read of `pcg_line_census.py --check` was not done: the check printed `sample_files=not read`. The rest passes: exit 0, routing table committed, `pcg_import_notes` 7 passed | yes |
| E4.7 | The local sample read of the potion names was not done. The receipt says `partial` and needs updating. The rest passes: list (a) 0 rows; the two cargo `--check` runs PASS (close-out) | yes |
| E4.12 | UI smoke row `load-restore-starter-characters` was not run (no Xvfb). The rest passes: `starter_seed` 36 ok, blacklist grep exit 0, name guard 0 hits | yes |
| E5.MC | Closure card. Its non-cargo parts pass: awk 10, grep 0, `monster_class_census.py --check --tsv` exit 0. It waits until E5.1 to E5.4 are set complete. Its name-guard clause reads `origin/tranche-47`, which does not hold this branch yet | no (a closure card) |
| E4.MC | Closure card. It waits on E4.4, E4.5, E4.6, E4.7 and E4.12 (above), on E4.13, and on E5.MC | no |
| E7.1, E7.2, E7.3, E7.4, E7.5, E7.6 | Closure cards. They run after E4.MC. E7.3 has a draft (`$T/arch-claims.md`) whose refuter has not run | no |

Under §7.13 alone, E4.MC cannot close until Xvfb is on a test guest, or the door lets ui-smoke run locally, and a
sample folder is supplied. Only the operator can clear that. Merging §7.14 into this branch turns the five run gaps
into STC-48 card R10.

### 3.4 The exact card id lists

**(a) complete (13):** E4.13c, E4.13n1, E4.13p, E4.13i, E4.13n4, E4.13n2, E4.13n5, E4.8, E4.11, E5.1, E5.2, E5.3, E5.4.
The E4.13n2, E5.1 and E4.13n1 rows each need their receipt or named test written in the same commit. E4.13n5 is
written with the (b) cards.

**(b) moved (14):** E4.13b, E4.13d, E4.13e, E4.13f, E4.13g, E4.13h, E4.13j, E4.13k, E4.13l1, E4.13l2, E4.13m,
E4.13o, E4.13q, E4.13.

**(c) cannot close now (13):** E4.4, E4.5, E4.6, E4.7, E4.12 (moved under §7.14 once merged); E5.MC, E4.MC,
E7.1 to E7.6 (closure cards, in order).

## 4. STC-48 epic text (ready to paste)

> Paste from the line below. The text names games by short label only. The repo paths and the build ids are kept
> because the commands read them.

---

### Epic: the import rows STC-47 left (436 rows), the 61 names, the open review findings

STC-47 closed with 436 difference rows in its committed lists (`cat tests/fixtures/pcg_characters/difference-count.txt`
-> 436 at `stc47/batch1` `3dc9117b4c`). STC-47 decisions §7.13 moves them here. Every row belongs to exactly one
packet. A packet owns its files: one writer per file. Run order: R1 to R6 and R8 to R10 may start together, except
where a card names an order. R7 starts after R1 and R2.

**Shared commands.** Run them from the repo root. Commit `part.awk` (below) to this package as `$E/part.awk`, where
`$E` is this epic's artifacts folder. `$D0` is the frozen STC-47 table, so each packet's population stays fixed:

```
D=$(git ls-files 'docs/stc/stc-47-*/artifacts/epic_0/difference-table.tsv')
git show 3dc9117b4c:$D > $E/stc47-table.tsv; D0=$E/stc47-table.tsv
ROWS()  { awk -v P=$1 -f $E/part.awk $D0 | awk 'END{print NR}'; }                 # population at the start
MECH()  { awk -v P=$1 -f $E/part.awk $D0 | cut -f5 | sort | uniq -c; }            # rows per mechanism
LEFT48(){ awk -F'\t' 'NR==FNR{k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' <(awk -v P=$1 -f $E/part.awk $D0) tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'; }
```

`part.awk`:

```
# Rows of packet P:  awk -v P=R1 -f part.awk <table>     Counts:  awk -f part.awk <table>
BEGIN{FS="\t"}
FNR==1{next}
{m=$5; b=$1; f=$2; p=""
 if(m~/^(creature-race-not-on-the-sheet|natural-attack-as-a-gear-line)$/) p="R7"
 else if(b=="oracle" && m~/^(armour-check-penalty|armour-and-shield-lines-no-engine-row|skill-parts-no-engine-row)$/) p="R2"
 else if(m=="gear-weight-not-read") p=(b~/^sf_/)?"R4":"R2"
 else if(m=="weapon-with-no-codex-row") p=(b=="skald")?"R4":"R1"
 else if(b~/^(cryptic|gunslinger)$/ && f~/^skill\.perception/) p="R4"
 else if(m=="skill-parts-no-engine-row" && f~/^skill\.knowledge/) p="R6"
 else if(b=="pf_Rogue" && f~/^skill\.disabledevice/) p="R1"
 else if(m~/^(weapon-attack-total|weapon-damage-ability|armour-or-shield-bonus-of-an-item|natural-armour-bonus|thrown-weapon-line)$/) p="R1"
 else if(m~/^(special-ability-no-engine-row|class-granted-bonus-feats|load-and-carried-weight-no-engine-row|class-spell-not-imported)$/) p="R2"
 else if(m~/^(drone-values-not-on-the-import|feat-target-not-resolved|feat-target-only-codex-holds|feat-only-codex-holds|spell-only-codex-holds)$/ || m~/-(ability-names|bulk-and-credits)$/) p="R3"
 else if(m~/^(casting-total-unattributed|casting-no-engine-row|psionic-manifesting-numbers|per-spell-numbers-no-engine-row)$/) p="R5"
 else if(m~/^(class-speed-bonus|armour-or-load-slows-speed|item-granted-skill-ranks)$/) p="R6"
 else p="UNASSIGNED"
 if(P!=""){ if(p==P) print; next }
 n[p]++; t++}
END{if(P=="") {for(k in n) print k"\t"n[k]; print "total\t"t}}
```

`awk -f $E/part.awk $D0` -> R1 39, R2 140, R3 84, R4 35, R5 16, R6 14, R7 108, total 436, and no `UNASSIGNED`.
At the start, `LEFT48 R<n>` prints the same number as `ROWS R<n>` for each packet.

**What a ruled row needs (every packet).** A row may be ruled only where the printed rule shows that the oracle departs
from it (STC-47 D-41; §7.11 answer 1). It is a line in `scripts/oracle_harness/pcg_import_parity/explained.tsv` (import)
or `explained_desktop.tsv` (sheet). Its decision column cites `Q-E1.7-<n>`, `Q-5c`, or `answer 1, decisions.md §7.11
(<book> <rule>)`, with the rule text quoted. Then `python3 -I scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check`
exits 0, and the citation awk
`awk -F'\t' 'FNR>1 && ($6=="" || $6 !~ /(Q-[A-Z0-9.-]+|answer [0-9]+)/)' scripts/oracle_harness/pcg_import_parity/explained*.tsv | awk 'END{print NR}'`
prints 0. No row is ruled only to close a card (§7.13). Where the oracle is right, the row is engine work.

**Acceptance form (every row packet).** `test "$(LEFT48 R<n>)" = 0 && echo R<n>_OK`, after the run that re-pins the
lists. Ruled rows leave the lists, so they count as closed. The two comparison tests pass with the oracle present. The
full suite is green at one head.
**Does not cover:** a new row that a packet's change adds in another packet's mechanism, because `$D0` is frozen.
The integration run's fate join (new rows against `$D0`) catches it.

#### R1: weapon and armour numbers in the engine (39 rows)

- **Mechanisms (`MECH R1`):** weapon-attack-total 21 (marksman 8, kineticist 6, ninja 4, pf_Paladin 2, shifter 1),
  weapon-damage-ability 6, armour-or-shield-bonus-of-an-item 3, natural-armour-bonus 3, thrown-weapon-line 2,
  weapon-with-no-codex-row 2 (alchemist splash: Throw Anything), the pf_Rogue Disable Device pair 2 (Codex 2 lower:
  masterwork tools). It also holds the Power Attack on the pf_Paladin heavy flail line and Weapon Finesse on the ninja's
  two-weapon line.
- **Owner files:** `src/rules_core/pilot_compute_corpus.rs`, `src/rules_core/pilot_compute/damage_total.rs`,
  `src/rules_core/equipment_effects.rs`, `src/rules_core/pilot_compute/combat.rs`,
  `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`.
- **Size, tier:** M, opus.
- **Ruled rows:** candidates are the splash Throw Anything rows and the composite bow Strength rating, if the rule text
  shows the oracle departs.
- **Acceptance:** `test "$(LEFT48 R1)" = 0 && echo R1_OK`.

#### R2: converter grants, gear weights and the load that follows them (140 rows)

- **Mechanisms (`MECH R2`):** special-ability-no-engine-row 53 (resistances, Skilled, trapfinding, rage, bonus feats;
  21 builds), gear-weight-not-read 34 (the non-SF builds; `.COPY=` EQMOD loss), load-and-carried-weight-no-engine-row 32
  (follows gear weights), oracle's load rows 16 (armour-check-penalty 7, skill-parts 7, armour-and-shield-lines 2: its
  sheet load is Light against Medium because of gear weight), class-granted-bonus-feats 3, class-spell-not-imported 2.
- **Owner files:** `crates/codex-ingest/src/pcgen_import/{convert.rs,ir_converter.rs,sheet_rule/**}` and one
  regeneration of `data/sheet_rules/**`; `crates/codex-ingest/src/lst_parser/**` and `data/corpus/**` (needs a lead
  grant for the corpus write, through its generator only).
- **Size, tier:** M-L, opus.
- **Ruled rows:** none expected. These are import or data gaps.
- **Acceptance:** `test "$(LEFT48 R2)" = 0 && echo R2_OK`. Also `gen_settled_corpus --check` and
  `rules_tables_package --check` exit 0.

#### R3: the importer: drone, feat and spell choices, SF names (84 rows)

- **Mechanisms (`MECH R3`):** drone-values-not-on-the-import 59 (sf_mechanic_drone: every drone value is absent on the
  Codex side), spell-only-codex-holds 6, feat-only-codex-holds 5, feat-target-not-resolved 4,
  feat-target-only-codex-holds 3, SF ability names 5, SF bulk and credits 2.
- **Owner files:** `crates/codex-ingest/src/pcg_import/**`, and the print path for the drone if it needs one.
- **Size, tier:** L, opus. Long pole two.
- **Ruled rows:** the drone's 59 need an engine feature (STC-47 §7.11 Q3) or an operator ruling. A lead may not rule them.
- **Acceptance:** `test "$(LEFT48 R3)" = 0 && echo R3_OK`.

#### R4: the comparison's readers (35 rows)

- **Mechanisms (`MECH R4`):** gear-weight-not-read 23 (sf_mechanic 19, sf_soldier 4: no bulk read on the Codex side),
  weapon-with-no-codex-row 8 (skald's shifter claw line is absent on the Codex side), the Perception pair 4 (cryptic
  and gunslinger, Codex 3 higher: Falcon's Aim, which the oracle omits; check it against Q-E1.7-9).
- **Owner files:** `crates/codex-ingest/tests/pcg_import_parity.rs`,
  `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `scripts/oracle_harness/pcg_import_parity/**`.
- **Size, tier:** S-M, sonnet.
- **Ruled rows:** the Perception pair, if Q-E1.7-9's rule covers it (cite `Q-E1.7-9`).
- **Acceptance:** `test "$(LEFT48 R4)" = 0 && echo R4_OK`.

#### R5: casting numbers (16 rows)

- **Mechanisms (`MECH R5`):** per-spell-numbers-no-engine-row 7 (pf_Paladin prepared times 2, psion Detect Psionics 2,
  unchained_summoner SLA 3), casting-total-unattributed 6 (hunter known 5, vitalist level 0 known 1),
  casting-no-engine-row 2, psionic-manifesting-numbers 1.
- **Owner files:** `src/rules_core/pilot_compute/class_casting_tables.rs`,
  `src/rules_core/pilot_compute/class_hunter_cavalier_swashbuckler.rs`,
  `src/rules_core/pilot_compute/spellcasting/spell_use.rs`, `apps/desktop/src/characterHub/spellDialogModel.ts`.
- **Size, tier:** S-M, opus. R9's R4-5 also writes `spell_use.rs`, so it runs after R5 in the same lane.
- **Ruled rows:** vitalist level 0 is a D-41 candidate once the rule text is read.
- **Acceptance:** `test "$(LEFT48 R5)" = 0 && echo R5_OK`.

#### R6: the hub's speed and skill rows (14 rows)

- **Mechanisms (`MECH R6`):** skill-parts-no-engine-row 9 (bard and skald Knowledge parts 8, pf_Rogue Knowledge
  Geography rank 12/1, from the headband), class-speed-bonus 3, armour-or-load-slows-speed 1,
  item-granted-skill-ranks 1.
- **Owner files:** `apps/desktop/src-tauri/src/character_hub.rs` (`land_speed_row`, the Knowledge reader),
  `apps/desktop/src-tauri/src/character_custom.rs`.
- **Size, tier:** S, opus. R9's R4-10 also writes `character_hub.rs`, so it runs after R6 in the same lane.
- **Ruled rows:** none expected.
- **Acceptance:** `test "$(LEFT48 R6)" = 0 && echo R6_OK`.

#### R7: the creature race on the sheet (108 rows; starts after R1 and R2)

- **Mechanisms (`MECH R7`):** creature-race-not-on-the-sheet 100 (all on pf_goldielocks: abilities, natural attack
  lines, senses, DR, fly speed, the Colossal load, and the scores, saves and skills that follow from them),
  natural-attack-as-a-gear-line 8.
- **Owner files:** the creature-race path under `src/rules_core/pilot_compute/`, and the HD band in
  `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`. That file is R2's, so R7 takes it after R2 merges.
- **Size, tier:** L, opus. Long pole one.
- **Ruled rows:** none. This is an engine feature (STC-47 §7.11 Q3), unless the operator rules otherwise.
- **Acceptance:** `test "$(LEFT48 R7)" = 0 && echo R7_OK`.

#### R8: the 61 names of ruling D-51 (same record name in two books)

STC-47 D-51 narrowed D-49 to feats: newest printing wins, which moves 1 number (Aquatic Combatant, +2 Swim). The other
61 names keep today's order, the core book first and then the first book by folder name. Each of them changes a number
when the newest printing wins. The list is `/home/ubuntu/cargo-target/stc47-handoff/batch4/d49-names-that-change-a-number-no-variant-lines.tsv`
(4 header lines and 62 rows of kind, name, book today, newest book; the variant-book lines are left out). The card
first copies it into `$E/d51-names.tsv`.

- **Count by kind** (`awk -F'\t' 'NF==4 && $1!="feat"{n[$1]++} END{for(k in n)print k, n[k]}' <list>`): equipment 22,
  ability 15, monster 9, companion 6, class_feature 3, race_trait 3, internal_flag 1, skill 1, trait 1. **Total 61**
  (`awk -F'\t' 'NF==4 && $1!="feat"' <list> | awk 'END{print NR}'`).
- **Owner files:** `src/rules_core/sheet_rule.rs` (`SheetRulePackage::find`), its twin
  `src/rules_core/pilot_compute/feat_prereqs.rs` (`feat_rule_index`), `src/rules_core/sheet_rule_book_collision_census.rs`
  (the drift test).
- **Size, tier:** M, opus, after a lead ruling per kind: newest printing wins, or today's order kept with a reason.
- **Ruled names:** a name that keeps today's order needs a line in `$E/d51-names.tsv` with the ruling and the rule
  or printing it rests on.
- **Acceptance:** every one of the 61 lines has a ruling
  (`awk -F'\t' 'NR>1 && $5==""' $E/d51-names.tsv | awk 'END{print NR}'` -> 0). `every_skill_bonus_feat_is_counted` and
  the collision census test pass, and every count the ruling moves is re-pinned with its command.

#### R9: review-4 findings still open (R4-5, R4-10, R4-11, R4-12)

The findings are in STC-47's `artifacts/batch_4/review-run-4.md` §2. R4-1 to R4-4 and R4-6 to R4-9 are fixed on
`stc47/batch1`.

| Finding | Severity | What | Owner file | Needs |
|---|---|---|---|---|
| R4-5 | medium, plausible | an item spell's DC takes the lowest level on any class list, occult and psionic lists included (`lowest_spell_level`, `spell_use.rs:171`). 4 ruled rows rest on it: `spell.helmoftelepathy.0.detectthoughts.dc` for druid, mesmerist, paladin and psion | `src/rules_core/pilot_compute/spellcasting/spell_use.rs` (after R5) | a lead ruling on which list gives "the spell's level", then a test |
| R4-10 | low, confirmed | creatures created before `dfb17bea87` keep unadjusted scores. The adjustment is made only at Create (`character_hub.rs:2018`), and nothing migrates it at load time | `apps/desktop/src-tauri/src/character_hub.rs` (after R6) | a load-time migration and an old-save test |
| R4-11 | low, declared shortcut | an item's `Attack` line reaches ranged lines only (`feat_skill_bonus_sheet_rules.rs:134` `shortcut:`) | `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs` | fold it into the melee lines, with a test |
| R4-12 | low | a converter test skips every typed `WEAPONPROF=` chain other than Enhancement without a count (`:403-405`) | `crates/codex-ingest/tests/rules_core_equipment_record_via_converter.rs` | a pinned count of the chains it skips |

- **Size, tier:** S-M, opus. R4-5 needs a lead ruling first.
- **Acceptance:** `git grep -n "shortcut: an \`Attack\` line here reaches the ranged lines only" src/` prints 0 lines.
  The R4-5 ruling is in this package's decisions, and the 4 helm rows are re-ruled or closed. R4-10's old-save test and
  R4-12's pinned count exist and pass.

#### R10: what the STC-47 tail and its close-out left

| Item | What is missing | Owner | Acceptance |
|---|---|---|---|
| UI smoke rows `import-errors-section`, `import-report-decline`, `load-restore-starter-characters` (STC-47 E4.4, E4.5, E4.12) | not run: the test guests have no Xvfb (`which Xvfb xvfb-run` printed nothing on test-01), and the door sends every run to a guest | guest set-up (operator), or `scripts/run_tests.sh` routing ui-smoke to a box with Xvfb | `RUN_DESKTOP_AGENT=<agent> node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline,load-restore-starter-characters` from `apps/desktop` passes |
| Local sample reads (STC-47 E4.4 `pcg_sample_dir_import::every`, E4.6's 38 samples, E4.7's potion names) | not run: no sample folder on the box (`CODEX_SAMPLE_DIR` unset) | operator supplies the folder | `CODEX_SAMPLE_DIR=<dir> python3 -I scripts/pcg_line_census.py --check` exits 0 with `sample_files=38`; the cargo sample test passes |
| `scripts/reclaim.sh` does not scan `~/cargo-target` | a dry run on test-01 would free 1.3KB while 53G sat in build folders of merged trees (retro `disk-full`, 2 events) | `scripts/reclaim.sh` + its selftest | a reclaim selftest case lists a build folder of a merged tree |
| The door's lock limit (14400 s) is shorter than a full run (20521 s, run 5) | retro `door-lock-limit-shorter-than-full-run` | `scripts/run_tests.sh` | the limit covers a full run, or a full run renews its lock; a test in `scripts/tests/test_run_tests.py` |
| A slow stage run through the door writes its per-test log to the guest's `/tmp` | the failing tests could be read only on that guest (retro incident, merge-tail) | `scripts/verify.sh` (slow stage) | the stage log names each failed test |
| A label shadows a slug in the feat prerequisite index | 6 variant-book feat names: the gate of the real feat is never checked. A `shortcut:` line skips them in the new test (merge-tail §4) | `src/rules_core/pilot_compute/feat_prereqs.rs` (R8's file: run after R8 or inside it) | the `shortcut:` line is gone; the Fighter catalog count is re-pinned with its command |
| 21 names where the variant feat wins over the original (packet B notDone, merge-tail §4) | a lead ruling | `src/rules_core/sheet_rule.rs` (R8's file) | ruled in `$E/d51-names.tsv` or a sibling list |
| Not checked in STC-47 | whether the operator-file test and the oracle pilot parity tests compared or skipped on the guest; `verify.sh --release` | none (runs) | the test log shows a compare line; `--release` passes |

- **Size, tier:** S, sonnet for the scripts. The rulings go to the lead and the operator.

---

## 5. What I ran and what I did not check

Ran (read-only): the stage greps over run 5's text log and the close-out's `text.log`, `pf1.log` and `pf2.log`; the
failed-test awk over `$T/verify-logs/*.log`; the five floor counts; `git diff --name-only 136a666f8e 3dc9117b4c`;
`check_difference_table.py --counts`; the rows-per-mechanism, rows-per-card and `LEFT` awks for 24 ids; the fate join
against `136a666f8e`'s table; the new-row and changed-row awks; `ruled_rows.py --check`; the citation awk; the G1 clause;
`cmp` of the ledger against `2373ca0e61`; `equipment_name_census.py --check` (to the scratchpad);
`test_equipment_name_census.py`; `book_onboarding_check.py`; `book_census.py --check`; `pcg_line_census.py --check`;
`monster_class_census.py --check --tsv`; the E5.2 and E5.3 awk and grep; the blacklist greps; the name guard over
`origin/develop...HEAD`; greps of run 5's logs for each card's named test; `part.awk` and `LEFT48` for R1 to R7 (sum
436); the D-51 count by kind; `git log` of the tail commits against the review-4 findings.

Not checked:
- No cargo. The 45 stages that were not rerun are green at `3dc9117b4c` only by carry-forward. The floors pass there
  by arithmetic, not by a run.
- The UI smoke rows, the local sample reads, `--release`, and whether the operator-file and oracle pilot tests
  compared or skipped.
- E4.13n1's print test by name, and E4.13n2's new-save round trip by name.
- The 436 rows row by row. The per-row causes in section 4 come from triage-4 §2.3 and the mechanism text, re-counted
  but not re-read.
- The D-51 names one by one. The 6 and 21 variant-book names of merge-tail §4 were not re-derived.
- Whether the rule text supports any ruled-row candidate (Throw Anything, composite bow rating, vitalist level 0,
  Falcon's Aim against Q-E1.7-9).
