---
canonical: true
owner: stc45-e7.1
purpose: STC-45 (abilities and feedback) retrospective, grounded in the retro log, the package's progress log and its receipts, written at E7.1.
date: 2026-12-06
bundle: STC-45
branch: tranche-45
---

# STC-45 retrospective — abilities and feedback

STC-45 closed with 91 cards on its board. It made every class-granted pick reachable or a printed rule, replaced
the two "ignore the count" switches with counted adds, let a pick be taken twice, fixed containers and the weapon
block (range, range bands, misfire, capacity), replaced the note editor, gave the Spells tab its sections,
filters, spellbook cap and printed page, and built the instruments the PCGen import needs: 55 test characters
made in PCGen, a comparison that names every difference, and six censuses. It did not build the import itself:
the operator moved Epic 4 and the rest of Starfinder to STC-47 on 2026-12-05 (`decisions.md §15`).

Every number below carries the command that produced it. Commands run from the repo root at the E7.1 commit
unless a path says otherwise. `PKG=docs/stc/stc-45-abilities-feedback`.

Numbers from the retro log come from

```
python3 scripts/retro.py summary --since 2026-12-03 --json
```

whose output at writing is kept in `$PKG/artifacts/epic_7/e7.1/retro-summary.json` (`generated_at` in the file;
the log keeps growing, so a later run reads higher). The window starts at the package's launch day (C0,
2026-12-03). The window also holds the last events of STC-44; where a figure is this package's alone it is
counted from the `stc45-*` shards and says so.

## 1. Raw tally

- **Board:** 91 card rows (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' $PKG/kanban.md | awk 'END{print NR}'`). It began at 85
  (C0). Discovered cards took it to 119; the operator's re-plan removed 29 (the 28 cards of Epic 4, and E6.5); E6.10
  was found after it (`acceptance-and-verification.md` G-CL, "Card count").
- **Runs:** 14 workflow runs (r1 to r14) and one side run of 26 read-only scouts — the rows of `progress.md`
  "Run handle". 62 dispatch-log rows
  (`awk '/^## Dispatch log/,/^## Operator replies/' $PKG/progress.md | awk -F'|' 'NF>3 && $2 !~ /---|Card/' | awk 'END{print NR}'`).
- **Commits:** 363 on the branch before this card's (`git rev-list --count origin/develop..d809576980`).
- **Retro events in the window:** 337 (`events.total`): incident 141, correction 91, verification 60, rework 27,
  resolution 10, deferral 5, note 3 (`events.by_type`). 274 typed by an agent, 63 derived by `verify.sh`
  (`events.by_origin`).
- **This package's alone:** 306 events from the `stc45-*` shards: incident 138, correction 85, verification 50,
  rework 22, resolution 7, deferral 4 (Python over `docs/retro/events/stc45-*.jsonl`, counting `type`; this card's
  own 5 events are in it).
- **Verification runs of this package:** 50; 35 `PASS`, 15 `FAIL` (the same Python, `result`). The last is the
  release check of this card: `bash scripts/verify.sh --release -j 6 --show-actuals` at `aac8273fdf`, 51 of 51
  stages, 13,102 s on this box with a cold build folder (`$PKG/artifacts/epic_7/e7.1/verify_release.log`).
- **Incident time lost, as the agents wrote it:** 464 minutes (`incidents.time_lost_minutes`; an agent's own
  rough figure, so an estimate). 4 incidents are marked silent (`incidents.silent`).

### 1.1 The difference count, at E1.7 and at closure

The comparison with PCGen (`tests/fixtures/pcg_characters/`, 55 files) listed **10,818** differences at E1.7
(`325c0fa0db`) and lists **10,735** at closure. Net −83. The import cards that would have taken the number down
(E4.13a to E4.13n) moved to STC-47; what moved here is Epic 3's weapon work.

```
git show 325c0fa0db:$PKG/artifacts/epic_1/difference-table.tsv | awk -F'\t' 'NR>1{c[$5]++} END{for(k in c) print k"\t"c[k]}' | sort > /tmp/a
awk -F'\t' 'NR>1{c[$5]++} END{for(k in c) print k"\t"c[k]}' $PKG/artifacts/epic_1/difference-table.tsv | sort > /tmp/b
join -t$'\t' -a1 -a2 -e0 -o0,1.2,2.2 /tmp/a /tmp/b | awk -F'\t' '$2!=$3'
```

77 mechanisms at E1.7, 72 at closure. 12 moved, 65 did not (a second count in Python agrees: 12 and 65, sums 10,818
and 10,735).

| Mechanism | At E1.7 | At closure | Change |
|---|---|---|---|
| `thrown-weapon-line` | 204 | 0 | −204 |
| `weapon-range-no-engine-row` | 46 | 0 | −46 |
| `critical-range-no-engine-row` | 25 | 0 | −25 |
| `two-weapon-penalty-not-in-the-weapon-row` | 5 | 0 | −5 |
| `firearm-attack` | 1 | 0 | −1 |
| `class-granted-bonus-feats` | 17 | 18 | +1 |
| `weapon-damage-ability` | 6 | 8 | +2 |
| `weapon-attack-total` | 1 | 4 | +3 |
| `iterative-attack-row-not-read` | 28 | 31 | +3 |
| `weapon-line-parts-no-engine-row` | 138 | 147 | +9 |
| `second-copy-of-a-weapon` | 23 | 39 | +16 |
| `weapon-row-names-the-base-weapon` | 545 | 709 | +164 |

Five mechanisms reached 0. The seven that rose are not new defects: a weapon line that had been one row under
`thrown-weapon-line` became comparable part by part, and its remaining parts are now counted under the mechanism
that names their real cause (the receipts of E3.6, E3.14, E3.15 and E3.16 give each move). The 65 unchanged
mechanisms hold 9,779 rows at both points (10,818 − 1,039 = 10,735 − 956); they are STC-47's
(`../stc-47-intake.md` item 9).

### 1.2 E0.5's book census, for STC-47

`python3 scripts/book_census.py --check` → `rows=186 pcc_total=339 difference=153 … our_folders=38 mapped_rows=38`.
Totals by column, Python over `$PKG/artifacts/epic_0/book-census.tsv` (`mapped == "none"` is a book we do not hold):

| | Books | `.pcc` files | Equipment | Feats | Spells | Classes | Races | Class features |
|---|---|---|---|---|---|---|---|---|
| Held (mapped) | 38 | 116 | 6,197 | 2,548 | 2,777 | 185 | 242 | 18,191 |
| Not held | 148 | 220 | 3,530 | 2,293 | 1,218 | 120 | 244 | 8,703 |

The counts are PCGen's records per book (`pcgen_*` columns). Of the 148 books not held, 121 are Paizo's and 27 are
other publishers'. 13 rows are needed by the test set (`needed_by_test_set` > 0); all 13 are held.

## 2. What the data says

- **The fence was the most frequent incident, and it was mostly the list being too narrow.** 64 of this package's
  138 incidents carry a recurrence key that names the fence (`files-you-own-fence-exit` 20, `fence-exit` 9,
  `fence-exit-new-file` 8, `files-you-own-not-closed` 5, and 22 under 18 smaller keys; Python over the `stc45-*`
  shards, keys holding `fence` or `files-you-own`). `scripts/files_you_own.py` lists callers of a symbol. It does
  not list a new file, a test's inventory row, a rendering component or a board file, and every card writes those.
  An exit that every card must make is noise, and it hides the exit that matters.
- **Our own card text was the most corrected artifact.** 55 of this package's 85 corrections name a card, the
  board, the breakdown, the acceptance file, a dispatch or the lead as the subject; 8 name a receipt; 4 a shard
  (Python, a regular expression over `subject`; a rough split, so an estimate of the shape and not a count to
  carry forward). `caught_before` is empty on 74 of the 85, so the log cannot say how early they were caught.
- **A card's row on the board decided whether it could run.** Three cards declined three times each because the
  Gate column lacked `sheet` (E8.4, E8.5) or the row gave no data slot (E2.12); six rows said Cargo `no` for a card
  whose acceptance builds the desktop app (`progress.md` "Run handle" r9, r11, r12; "Open blockers"). Each cost
  three agents and a run.
- **The full gate found what the cards did not.** E3.MC and E8.MC's first full gate was red in 4 of 51 stages and
  found four cards (E3.17, E3.18, E8.12, E8.13); the second found E6.10. A data card had run its own tests and
  skipped the corpus sweep and the rule package check (key `data-card-skips-corpus-sweep-and-rule-package-check`,
  3). E6.10 put those three checks into `verify.sh --quick` when `data/` differs from the fork point: a control,
  not a warning.
- **The slow tier drifted three ways:** a slow test not listed (5 under two keys), the tier not run (3), a listed
  test red on the branch (2, one of them silent). E8.11 closed the list (`slow-list-check` is now a gate stage).
- **A test guest cannot run the UI smoke.** 4 incidents under `test-guest-cannot-run-ui-smoke`, and this card's
  own under `smoke-sent-to-guest-without-display`: the door sends a smoke run to a free guest, the guest has no
  display server, and the run stops in under a minute. It was seen only when a guest happened to be free.

## 3. What worked

- **Instruments first.** Epic 0 and Epic 1 built the censuses and the comparison before any fix. Every later card
  had a number to move and a file that showed it had moved.
- **The test guests.** A full gate with the slow tier on a fresh guest took 6,962 s (E8.MC, r14, the door's result
  file) and left this box free for three lanes.
- **Tokens as lock folders across runs** (`$HOME/cargo-target/stc45-locks`). Two runs were live at once for most of
  the package and no two cards held `hub`, `sheet`, `data` or `gate` together.
- **The merge check as a real gate.** No epic closed on its cards' own word; five discovered cards came from it.
- **A re-plan when the 1.5 rule fired.** E1.7 found 14 cards where the plan had 0; the lead re-measured, held Run C
  and asked (D-24). The later move of Epic 4 was the operator's choice, made with that figure in hand.
- **Read-only scouts at the side.** 26 plans for the import cards, written while the build lanes were full; they go
  to STC-47 with the cards (`artifacts/epic_4/scout/`).

## 4. What did not work

- **The fence list** (§2): 64 incidents, most of them a card doing what it had to do.
- **Board columns written by hand.** Gate, Cargo and the data slot were wrong on at least 10 rows (§2). The lead
  fixed each row when it failed; nothing checks a row against its card's files.
- **A map file for generated data.** E6.4 wrote 2 Starfinder package files from a map; the converter does not
  write those bytes, and the full gate went red (E6.10). A file a tool writes is changed by changing the tool.
- **A piped rebase.** `git rebase … | tail -1 && git push` hid a conflict (1 silent incident, E8.MC r14).
- **A census file is a photograph.** `class-spell-lists.tsv` was written at E0.6 and went stale when Epic 8 gave
  seven classes their own spell tables. No stage runs its `--check`; this card found it at the final scan and
  wrote it again (absent rows 54,998 → 52,689 of 61,733 PCGen rows; the count lines of the file, before and after).
- **A lane tree's generated corpus bundle went stale.** The dev app reads
  `apps/desktop/src-tauri/resources/corpus_bundle`, a folder git ignores. The main lane's copy was made on
  2026-12-04, before Epic 8's data. At the final scan one smoke row was red five times, and the other 37 rows had
  passed on old data without saying so. `node scripts/gen-corpus-bundle.mjs` cleared it; all 38 rows then ran
  green in one run. Nothing in the smoke runner makes or checks the bundle.
- **The release check dirties its own tree.** `verify.sh --release` writes its retro event to
  `docs/retro/events/` inside `.worktrees/release-check`. The file is untracked, and the next release check
  refuses a release tree with uncommitted changes. This card moved the line to its own shard by hand.
- **The account's weekly limit stopped r11** at wave 8 with two cards dead mid-work (`progress.md` r12).

## 5. Changes for the next bundle

1. **`files_you_own.py` lists what every card writes:** the card's receipt folder, `kanban.md`, `progress.md`, the
   test inventory pair, the retro shard, and a new file under a folder the card already owns. A fence exit is then
   an exit.
2. **A board check:** a card whose named files include `CharacterSheet.tsx`, `character_hub.rs` or `data/` has
   `sheet`, `hub` or the data slot; a card whose acceptance names a smoke row or `cargo` has a Cargo slot. Run it
   before every dispatch.
3. **The door keeps a smoke run on a box with a display** (or the guests get one). Until then a smoke run sets
   `RUN_TESTS_GUESTS=` and says so.
4. **Every committed census has a `--check` in the gate**, or its file carries the commit it was taken at in its
   name. E0.6, E0.8 and E0.9 have a `--check` that no stage runs.
5. **No pipe after a git command that can fail.** Status on the next line, as `verify.sh` does.
6. **`caught_before` is required on a correction**; 74 of 85 lack it.
7. **Generated package files are never written from a map** (STC-47 inherits the converter and both rule
   packages).
8. **The smoke runner makes the corpus bundle before it starts the app**, or refuses one older than `data/`.
9. **The release check writes its retro event to the caller's tree**, not its own. Until then, the card that
   runs it moves the line and checks `git -C .worktrees/release-check status --porcelain` prints nothing.

## 6. Not covered

- This retrospective does not measure the import: no card of Epic 4 ran here. DoD rows 7 to 12 are STC-47's.
- The 27 open Starfinder census rows and E6.5 (skill ranks) are STC-47's (`../stc-47-intake.md` item 10); Cyberpunk
  RED's choice gaps (E6.6 to E6.9) and the three monster caster classes are deferred by the operator (4 open
  deferrals, `deferrals.open_items`).
- The eight rule questions of E1.7 (`progress.md` "Operator questions", Q-E1.7-1 to Q-E1.7-8) have no reply; each
  stays a difference and goes with E4.13n.
- No timing here was taken with `scripts/test_timing.py` on a quiet box; the timing rows in `progress.md` are one
  sample each on a busy box.
- The split of corrections by subject (§2) is a regular expression over free text.
