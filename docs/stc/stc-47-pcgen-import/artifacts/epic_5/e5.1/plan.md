# E5.1 plan, run B4 (read-only stage; no code)

SHA read: `7d9fcf84f50e8dd92f5a7449d81238b3606bc7f8` (`origin/tranche-47`). Base check `b7de7a56a5` ancestor: OK.
Card branch: `origin/stc47/e5.1` = `329b26ead304c40949d4a18ba13ec21e581fcd08` (one save commit, parent `2098d110f9`).
Lane tree `.worktrees/stc47-monster`: on `stc47/monster`, HEAD = the save commit, `git status --porcelain` 0 lines.
Kanban: E5.1 `todo`; E0.MC, E0.1 `complete`.
Read whole: the card, the lead's note for Run B (all four parts), `scout.md` of B4, B2 `scout.md` and `plan.md`,
B1 `plan.md`, B2's retro and logs, and the save commit's code diff line by line.

**This file is a delta.** The builder reads, whole and in this order:
1. `/home/ubuntu/cargo-target/stc47-handoff/B1/e5.1/plan.md` (decisions P-1 to P-8, twin table §5, saved shapes §6,
   count method §8);
2. `/home/ubuntu/cargo-target/stc47-handoff/B2/e5.1/plan.md` (what the save commit holds, findings F-1 to F-8,
   steps A to H);
3. this file. Where they disagree, this file wins, then B2, then B1.

No cargo command was run in this stage. New figures below come from one Python script written here,
`$HAND/logs/roster_join.py` (reads files extracted from `329b26ead3` with `git archive` into `$HAND/scratch`; it
mirrors the Rust lookups, it does not run them). Command for every figure of §1:
`python3 $HAND/logs/roster_join.py $HAND/scratch $HAND/scratch/MONSTER_BOOKS.json [--by-key] [--names]`.
Logs: `$HAND/logs/roster_join.log` (by name) and `roster_join_by_key.log`. Both logs list creature names: they stay
in `$HAND`; no line of them goes into the repo, a receipt or a retro event (counts only).

## 1. Four things that moved against the B2 plan (two corrections logged in `$HAND/retro`)

**N-1. The race's identifier is the package row's `key`, not its `name`.** A row of
`data/rules_tables/<book>/monster_data/MONSTERS.json` has both; 191 of 1,197 rows have `key != name`. The converted
record's file slug is `slug(key)`. The save commit's `monster_race` (`race_resolver.rs:1370`) matches `name`.

| Match the row by | Distinct identifiers | Resolve end to end | No converted record of that slug |
|---|---|---|---|
| `name` (the save commit) | 1,185 | 985 | 180 |
| `key` (this plan) | 1,177 | 1,159 | 0 |

"Resolve end to end" = a converted record of that slug, the `RacialHitDice` fact on it, a Monster-tagged class
record with chassis rows under the fact's rule id, the same book, the same count as the row's `monster_class` tail,
the same size as the record's `BaseSize` fact. All 182 rows that miss by name have a converted record on the same
source line (join on `source_file`, `source_line` against `provenance.closure_rows`): the miss is the key choice,
not missing data.
**Change:** `monster_race` matches `key` in any case (not `name`); the roster's `race_id` is `race:` + lower-cased
`key`; the label the player reads is `name`. The three acceptance creatures have `key == name`, so the test's ids
stand. B1's P-4 check (slug of `race_id` equals the record's slug) then holds by construction; keep it as a test.
B2's F-3 shrinks to: 0 expected, the two-source test proves it.

**N-2. `racial_hit_dice` reads kind `race` first and stops there.** 18 slugs exist in both kinds
(`data/sheet_rules/*/race/` and `*/monster/`). For 9 of them the race-kind record states no fact, so the monster
record of the same slug is never read. **Change:** take the first of (`race`, `monster`) whose record states the
fact, not the first that exists. The S1 seed (`sheet_rule.rs:2529` at the save commit) must pick the same record:
one helper, two callers. The 9 race-kind records that do state the fact (B2 F-1) are not among the 39 rostered
races (0 of 9 by slug), and they are not package rows, so the roster never offers them; F-1's test stays as the
proof.

**N-3. `corpus_book` is not the data folder name for one book.** `MONSTER_BOOKS` spells the first bestiary book's
`corpus_book` differently from its `data/sheet_rules` folder and its own table path. B2's F-2 test ("compare
`corpus_book` with the book of the rule id") fails for every row of that book as written (my first run: 282
disagreements, the three acceptance creatures among them; 0 with the right key). **Change:** the equal key is the
first path segment of the index row's `monsters` field (the table folder). Do not rename `corpus_book` (other
readers; out of scope). `monster_race`'s "smallest book" must order by that same folder name, so that it and
`SheetRulePackage::find` pick one printing. 20 keys appear in two books (12 by name): the first book wins, 20 is
the count for the receipt (re-derive it there).

**N-4. Expected roster size.** B1 and B2 said "about 1,100". By the mirror: 1,159 monster entries, plus the 39
races. 70 of the 1,159 hold more than 20 racial hit dice (largest 33); they name 23 of the 41 Monster-tagged class
records. 18 identifiers are withheld: 9 by N-2 (0 after its fix, if the monster record states the fact; measure),
9 whose monster record states no fact (all one book of the 14; a mechanism to name from the converter's defects,
by count). These are estimates until the roster test prints its own number; the receipt's headline is the roster
test's count with this script as the second implementation (run it again on the final data).

## 2. What else was checked here

| Check | Result | Command |
|---|---|---|
| Dry merge of the save commit with `origin/tranche-47` | clean, 0 conflict lines; 0 files changed on both sides | `git merge-tree --write-tree --name-only origin/stc47/e5.1 origin/tranche-47`; `comm -12` of the two name lists from the merge base |
| Data changed on `tranche-47` since the merge base | 25 files, all `data/rules_tables/**` spell lists; 0 under `data/sheet_rules` or `data/starfinder-1e` | `git diff --name-status 2098d110f9 origin/tranche-47 -- data` |
| Another branch that bumps the converter version | none: `tranche-47`, `develop`, every `origin/stc47/*` and `tranche-46` read `0.15.0` | `git show <ref>:…/convert.rs \| awk '/CONVERTER_VERSION: *&str/'` |
| Live cards that touch this card's files | e6.4a: `sheet_rule.rs` at two hunks (near 2040 and in `evaluate_tests`), not at 638 or 2529; dry merge clean. e4.2: `multiclass_fold.rs` and `character_hub.rs` auto-merge; the one conflict is the generated `docs/testing/test-inventory.md` (render it again). e4.13n2: `character_hub.rs`, clean | `git merge-tree` of the save commit against each branch |
| An earlier chassis arm that could catch a monster class id (B2 §9 gap) | arms before the generic one: Fighter, Wizard, `table_class_id`, the four book enums, `untabled_base_class_chassis`, `crb_untabled_class_chassis`; each matches a closed list of conventional classes. Read by their conditions only (lines 816 to 1093), not their lists | `git show origin/stc47/e5.1:src/rules_core/pilot_compute/class_occult_and_psionic.rs` |
| Monster-tagged class records | 41 files, 41 slugs, 0 slugs in two books, 0 without base attack and three save targets | the script's first line |
| The race picker has no text filter today | 0 hits for filter or search in `raceRoster.ts` | `git grep -n -i -E 'filter\|search' origin/stc47/e5.1 -- apps/desktop/src/characterHub/raceRoster.ts` |

All line numbers in the three plans are of `329b26ead3`; they shift after the merge. Find by symbol, not by line.

## 3. Order of the changes

One cargo command at a time. Failing test first, its failing line quoted, then the smallest change.

**A. Before the first write.**
1. FIRST COMMAND (wrong base) in the lane tree.
2. Locks. `classcore` is the contended one (holder at scout time: `e6.4a B3`). Take it **first**, holding nothing
   else. If it is held by another run: poll every 60 s for up to **240 min** (lead's note, part 3; not 90) with
   `scripts/wait_for.py --limit`, still holding nothing. Then `lane-monster`, `data`, `hub`, the build slot.
3. `git status --porcelain`; `git merge origin/tranche-47` (expected clean, §2). If e6.4a has landed by then, the
   merge brings its `sheet_rule.rs` hunks; if not, merge again before step H's verify (lead's note).
4. `files_you_own.py` again (the committed `files_you_own.txt` is from B1): the card's list, B1 §2's six files,
   `src/rules_core/rules_catalog/monster_chassis.rs` (read only).
5. RED on record: the lead's grep exits 0 on this branch (the test is in the save commit). Quote it against
   `origin/tranche-47` (exit 1) and say so.

**B. Prove the data** (B2 step B, unchanged): run the converter on the committed tree; `git status --porcelain --
data` must print 0 lines. Else the new output wins and `data_diff_check.py` (B2 logs) must print 0 in its last
row. Licence and PI check. No converter change is planned after this step, so the data is made once.

**C. The real RED, then compile** (B2 step C). Add the refusal tests of B2 F-4 and F-5 first: they fail today
with `class_chassis.unsupported` where the new id is wanted. That is the observed RED of this card.

**D. The race side** (`race_resolver.rs`, `race_creation.rs`, `sheet_rule.rs`, `race_catalog.rs`), B2 step D with
N-1 to N-3:
1. `monster_race` by `key`, ordered by table folder (N-1, N-3). Then the `RaceCorpus` monster map from
   `MONSTER_BOOKS`: size, type, speeds, ability changes; races win a shared key; `race_keys()` unchanged.
2. `racial_hit_dice` and the seed share one "record of this race" helper (N-2).
3. The two-source test over every row with a `monster_class`: size, `n`, book (by table folder), slug. Each
   disagreement withholds the race and names its mechanism. Its printed count is the receipt's headline.
4. `race_creation_chassis` for a monster race; `race_types` for a monster race only (P-8). After the seed change,
   check the Naga's six scores and attack rows do not move twice (B2 D.4).

**E. The class side** (B2 step E): F-5's named id with the `class_chassis.unsupported` fallback standing down for
it; F-4's refusals, alone and in a mix; each of the 23 named Monster-tagged records has a row at level 1 and at its
largest granted `n` (this covers the 70 above 20); F-1's test; F-6's count (30 class names in the facts, 23 reached
from the roster: name the 7 others by mechanism, they are race-kind and companion records).

**F. The hub and the picker** (B2 step F). The roster appends the resolving monster races after the 39, one
diagnostic line per withheld race. Pin: level-up and the class roster offer no monster class. `raceRoster.ts`: one
"Monster" group and one text filter over the label (the list goes from 39 to about 1,200 entries; without a filter
the picker is not usable). No number is derived in TypeScript.

**G. The acceptance test, finished** (B2 step G): the saved file loads back equal; land speed (and the Couatl's fly
speed) equals the package row; the mixed creature's base attack is the fold of both rows. The three hand rows get
their Python command in the receipt (B2 F-8).

**H. Sweep, one verify, audits, receipt** (B1 step 8, B2 step H). Before the verify: merge `origin/tranche-47`
again if it moved; render the test inventory again. Name gate on the net diff before the push
(`git diff origin/develop...HEAD | python3 -I scripts/name_term_guard.py --scan-stdin --token-shapes`, 0 hits).
`pf_seed_render_hash.rs` must not move (`print` token not held: if it moves, stop). Push
`git push origin HEAD:refs/heads/stc47/e5.1`, never forced.

## 4. Every twin the number must move on

B1 §5's table stands (class line, base attack and saves, hit points and skill points, size modifiers, carrying
capacity and damage steps, size and vision words, speed, ability changes; each on the hub snapshot, the printed
sheet, and the comparison through the fold). Two notes:
- Land speed: `land_speed_row` (`character_hub.rs`) returns no row and no error for a monster race today. The
  acceptance test can pass with the speed absent from the sheet and the printed sheet. Step G's assertion closes it.
- All callers of `race_size_for_race_token` move together because the fix is inside the function. N-1 changes what
  it matches (key), so the size twin and the hit-dice twin read one identifier.
Not held: `map` (import files), `print`, `adapter`. If a comparison row needs one, commit and return `declined`
naming the file.

## 5. Saved shapes

None changes (B1 P-4). `race_id` takes new values (`race:` + lower-cased key); `class_levels` takes a monster class
id as an ordinary first entry. No field, no version, so the old-save rule owes no test; the acceptance test still
asserts a load back equal. No existing race gains `race_types`, and a race key resolves to its race first, so no
saved character's number moves; the unchanged seed and print hashes are the proof.

## 6. Tests and what each proves

B2 §7's table stands. Changes to it:

| Test | Change | Proves |
|---|---|---|
| two-source agreement over the monster roster | join on `key`; book compared by table folder; prints its resolved count | N-1, N-3; size, `n`, printing, slug for every offered race |
| a slug held by both kinds reads the record that states the fact | new | N-2 (9 identifiers) |
| the roster's `race_id` slug equals its record's slug, for every monster entry | from B1 P-4 | no race is offered whose size resolves and whose hit dice do not |
| `raceRoster.test.ts` | the Monster group, the filter | one generic pass; not a click-through of the form |

## 7. What this plan's proof does not cover

- No cargo command was run. Whether `329b26ead3` compiles in either workspace is unknown.
- `roster_join.py` is my reading of five Rust functions, in Python, over the save commit's data. Its "chassis"
  test is "the class file holds a base attack target and three save targets", not `row_at(n)`. The 1,159 is an
  estimate until the Rust roster test prints its count.
- The 9 monster records with no fact, and the 9 slugs of N-2: counted, not read. Whether the N-2 fix recovers all 9
  is not measured.
- The earlier chassis arms were read by their conditions, not by the class lists behind them.
- Not checked: `validate_hit_point_levels`, starting wealth and feat seeds for a monster class as the only class;
  whether `MONSTER_BOOKS` loads in the ingest crate's caller of `race_size_for_race_token` (step B exercises it);
  what a held monster record's other effects (natural attacks, spell-like rows) put on the sheet after the seed
  change (B2 D.4: count the effect kinds left unread; that ground is E5.2 and E5.3's).
- Dry merges were made against today's heads; e6.4a, e4.2 and e4.13n2 are live and may move.
- Three creatures read end to end; every population claim rests on counts.
