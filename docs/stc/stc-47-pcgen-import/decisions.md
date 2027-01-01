---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: decisions
date: 2026-12-06
status: planning — §1, §2 and §7 are operator rulings (§7 answered 2026-12-06); §3 to §6 and §8 hold lead defaults the operator may overrule, except D-2 and D-7 (ruled) and D-4 (overruled)
---

# STC-47 Decisions

Rulings are quoted from `../stc-47-intake.md` (items 8, 9, 10 and its order paragraph) and from the operator's
instruction of 2026-12-06. Quotes are cut with `[…]` where they named a publisher. A choice the operator made from a
list is given as the option's words. Every figure carries its command; commands run from the repo root on
`tranche-47` at `b7de7a56a5`. `S` is `docs/stc/stc-45-abilities-feedback`.

## §1 Scope rulings (operator)

1. **Monster classes move here** (2026-12-05): *"3.  Move to stc-47.  We do want characters to play monster classes
   but it isn't a priority"*. Scope (2026-12-06): the operator chose **"Keep the first 3 in 47"**. STC-47 makes
   Guardian Naga, Spirit Naga and Sorcerer/Cleric (Arcane) playable and counts the other monster and kit classes in
   the pinned data. The classes past the three go to a later package, sized by that count.
2. **The import moves here** (2026-12-05): *"Move all of e4.  And find a good place to stop starfinder,moving the
   remainding work to stc-47.   I want to wrap 45 and then start 46 and 47 in parallel"*. All 28 cards of STC-45's
   Epic 4 moved, none started (`awk '/^### E4\./{n++}END{print n}' $S/epic-breakdown.md` prints 28).
3. **The books go to STC-48** (2026-12-06): the operator chose **"Import now, books to 48"**. The first-party PF1e
   books we lack are `../stc-48-intake.md` item 2. Earlier ruling it rests on (2026-12-03): *"We should already have
   all of them in, anything missing is a huge bug"*.
4. **Other publishers' books leave this repo** (2026-12-06): *"The non […] books need their own repo and will use
   the packaging system."*
5. **The upgrade path is not touched** (2026-12-06): *"My testers are not upgraded yet. I don't want to break the
   upgrade thing yet. That is what I wanted to bump"*, and *"Only item 3 to STC-48"*. No legacy wire value is removed
   here. STC-47 only retargets the retirement notes to 0.48.
6. **The two refused files** (E4.13l, 2026-12-06): the operator chose **"Make both work"**. Both files stay in the
   test set. `pf_goldielocks` closes through the monster class work "and its race". `sf_mechanic_drone` closes when
   the import takes drone companion files. No `ruled` row, no file dropped.
7. **Starfinder skill ranks** (E6.5, 2026-12-06): the operator chose **"Creation + sheet"**. Creation asks for the
   level-1 ranks, the sheet lets the player change ranks at any time, and the backend refuses more than the level's
   maximum.
8. **Order against STC-46** (2026-12-05, `../stc-46-rule-packs/decisions.md §3`): *"Make sure our epic orders are
   such that we do work that is blocking stc47 first. When that is cleared we can start that to run in parallel."*
   STC-46's Run 0 is in `develop` (`git merge-base --is-ancestor 1d418a5b46 origin/develop` exits 0).
9. **Build the package; fan out wide** (2026-12-06): *"review the scope document.  use the stc builder still to
   build a workflow instruction set that uses ultracode.  we want to fan out as widely as possible.  use appropriate
   scaled subagents like opus and sonnet and haiku where appropriate."* This is the instruction to author the
   package. It is not the go to launch (`scope-draft.md §7`).

## §2 Rulings on the rule differences (operator, 2026-12-06; cards E4.13n1 – E4.13n5, and E4.13d for §2.11)

The questions are in `$S/progress.md ## Operator questions`. Q-E1.7-5 was mooted by STC-45 card E3.15. A `ruled` row
names its Q id and its section here, for example `Q-E1.7-8, decisions.md §2.3`. The row counts are the table's at
`b7de7a56a5`: `awk -F'\t' 'NR==FNR{c[$1]=$2;next} FNR>1&&c[$5]=="E4.13n"{n[$5]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`
(107 rows in all; 112 at E1.7, E3.15 removed 5).

1. **Q-E1.7-1 (90 rows): PCGen's way. A fix.** The sheet's melee and ranged attack lines are base attack + ability +
   size, with no weapon, and print every iterative attack (`+15/+10/+5`); each weapon line keeps its own number.
   Card E4.13n1.
2. **Q-E1.7-3 (4 rows): one skill per specialty. A fix.** Craft, Perform and Profession are one skill per specialty
   (Perform (Dance), Profession (Cook), ...), each with its own ranks; the sheet prints a line for each one taken.
   Card E4.13n2.
3. **Q-E1.7-8 (3 rows): Codex's way. A `ruled` row.** The armour check penalty applies to the skills it hits, per
   the rules (PCGen departs). Card E4.13n5.
4. **Q-E1.7-2 (2 rows): keep it apart. A `ruled` row.** The Cleric's domain slot stays its own line (it holds only a
   domain spell). Card E4.13n5.
5. **Q-E1.7-7 (2 rows): keep the whole name. A fix.** A player-made item's name is not cut at 120 characters; the
   sheet wraps a long name. Card E4.13n3.
6. **Q-E1.7-9 (2 rows): Codex's way. A `ruled` row.** The worn aeon stone's +2 insight applies (PCGen departs). Card
   E4.13n5.
7. **Q-E1.7-4 (1 row): Codex's way. A `ruled` row.** A carried crossbow prints its normal two-handed attack;
   one-handed firing is a table choice. Card E4.13n5.
8. **Q-E1.7-6 (1 row): Codex's way. A `ruled` row.** Items in no equipment set are kept as Not Carried. Card E4.13n5.
9. **Q-E1.7-10 (1 row): Codex's way. A `ruled` row.** An item held in both hands is 1 piece, as the file says (PCGen
   departs). Card E4.13n5.
10. **Q-E1.7-11 (1 row): add the trait record. Data.** The campaign trait Chance Savior enters our own data with its
    +2 initiative. STC-47 also counts the traits the test set names that our data lacks. Cards E4.13n4 and E0.2.
11. **Q-5c (2 rows, *scout*): Codex's way, 30 ft. A `ruled` row.** A fighter in heavy armour moves 30 ft, by the
    rulebook (PCGen prints 20 ft). The operator's pick of 2026-12-06 is §7.7. A row names `Q-5c, decisions.md §2.11`.
    Card E4.13d writes the 2 rows (D-25).

Items 1 – 10 came from the E1.7 questions. Item 11 is the one answer of §7 that makes a `ruled` row; Q-5a, Q-5b
and Q-5d are fixes and stand in §7 only (§7.5, §7.6, §7.8). Of the 11 rulings here, 3 are fixes, 1 adds data and 7
are `ruled` rows. The first six `ruled` rulings cover 10 rows today (3+2+2+1+1+1, the command above); §2.11 adds 2
rows by the scout's count, not re-run, so 12 in all.

## §3 Lead defaults (LEAD, 2026-12-06; the operator may overrule each before launch)

Each row is a lead default, not an operator ruling, unless it says otherwise. Rows marked **Q** were put to the
operator in §7, who answered on 2026-12-06: D-2 and D-7 are now **ruled by the operator** (§7.2, §7.3); D-4 is
**overruled** (§7.1). The rows keep their first text so the history reads.

| ID | Default | Why | Alternative not taken |
|---|---|---|---|
| D-1 | Folder `docs/stc/stc-47-pcgen-import/`; branch `tranche-47`; board `./kanban.md`; lead tree `.worktrees/tranche-47`; lane trees `.worktrees/stc47-<lane>` on branches `stc47/<lane>`; build folders `$HOME/cargo-target/stc47-<lane>`. Lane `main` is the exception: it runs in the lead tree `.worktrees/tranche-47`, so no `stc47-main` tree and no `stc47/main` branch exist (`workflow-instruction.md §2` Isolation) | the overlay's naming; the `stc47-` prefix never meets `stc46-*` | — |
| D-2 **Q, ruled by the operator 2026-12-06 (§7.2, "Yes, add it")** | **The Dragon racial class and the Gold Dragon race are in scope, as the race of `pf_goldielocks`** (card E5.4). They are the race's own levels (8 racial hit dice, 22 from the age kit), not a class a player picks | §1.6 says "Make both work" and "and its race"; with only the three classes DoD row 2 cannot hold. Evidence: the `CLASS` lines of `scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt` | `pf_goldielocks` leaves the set with a `ruled` row (the operator refused that in §1.6) |
| D-3 | E5 is one generic mechanism, not one card per creature: a monster race is a race, and its racial hit dice are class levels (E5.1). The naga races and their Aberration hit dice come through it | the oracle gives every host race its levels the same way (`MONSTERCLASS`); per-creature cards repeat the work | a card for the naga races and a card for the racial hit dice |
| D-4 **Q, overruled by the operator 2026-12-06 (§7.1, "Keep the name")** | *Was (lead default, no longer stands):* the starter character of E4.12 is named by function in code, data, tests and docs, gated by a name grep that prints 0. **Now:** the exception of 2026-12-03 stands. E4.12's starter character keeps its name; that one name, on that one starter character, is the only third-party name allowed. The brand-name rule of 2026-12-05 is otherwise unchanged. No rename card is needed: the committed build folder under `tests/fixtures/pcg_characters/` keeps its name and its difference rows. The gate is G-6's first three clauses (D-24) | the operator's pick | name it by function (the old default) |
| D-5 | **Chance Savior is a one-record exception** (card E4.13n4), like E4.12's. The record is our own words: the name and the +2 initiative, no copied text. Before it writes, the card checks the licence matrix and the PI list; an unclear status is `blocked-escalated`. It adds a row to `docs/governance/ogl-pi-blacklist.md` and a test. This overrides STC-42 `decisions.md §22` for this record only, on the authority of §2.10 | the trait's book is one we do not hold, and the books went to STC-48 (§1.3) | bring the book in through E4.10 |
| D-6 | A trait E0.2 finds missing from a book we do not hold gets no record here. It goes to the intake for its own ruling | D-5 is not a precedent | — |
| D-7 **Q, ruled by the operator 2026-12-06 (§7.3, "Onto its mechanic")** | **A drone companion file imports onto its mechanic**, not as a character of its own (card E4.13l2). With no mechanic to take it, the import lists the drone under "Import Errors". The refusal "by design" at `crates/codex-ingest/src/pcg_import/map.rs` (SD-42 `decisions.md §21` Q-A) is reversed for the import; `sf_drone_companion.rs` and `pcg_import_sf.rs` change with it | Codex prints the drone on its master's sheet today; a drone sheet of its own is a new kind of character | the drone as its own character |
| D-8 | **Every row of the difference table has an owner that is a card of this board.** E0.3 writes the owner map. The 8 mechanisms closed STC-45 cards owned (489 rows) go to E4.13o (weapon lines, 225 rows), E4.13p (item spells, 153) and E4.13q (psionic manifesting, 111). E4.8 keeps its 120 rows. The 6 rows E4.9 names but does not fix go to E4.13d. Check: `scripts/oracle_harness/check_difference_table.py … --board docs/stc/stc-47-pcgen-import/kanban.md` ends in `OK` | a row with no open owner never closes | leave them to the parent card E4.13 |
| D-9 | An E4.13 card takes its population from E0.3's output file, never from the moved card text | the text is stale: E4.13f 862 rows (text 686), E4.13a 659 (656), E4.13g 489 (488), E4.13n 107 (112); command in `scope-draft.md §2` (`OWN`) | — |
| D-10 | **E0.4 is the one card that may raise the committed difference count.** It makes the comparison read a parameterised feat's parameter, a prepared caster's class list and the proficiency part of a Starfinder weapon's category. Its receipt gives the old and the new count with the command. It runs before E0.3, so the new rows get owners | DoD row 1 says "every printed value compared"; a count of 0 over a narrow comparison ends scrutiny (`AGENTS.md` rule 7) | name the three shapes as not covered |
| D-11 | `ruled` rows exist only for the seven `ruled` rulings of §2: Q-E1.7-2, -4, -6, -8, -9, -10 and Q-5c (§2.11, added 2026-12-06 by §7.7). The `why` cell is `ruled`; "oracle-departs" may stand in the decision text only. The 12 rows (10 measured, 2 *scout*) are a figure, not a cap: rows are build × field and may move as fixes land | the test accepts any `ruled` row whose decision holds a section sign | a hard cap of 10 |
| D-12 | DoD row 3 is bounded to named sets: the 62 builds of the committed set, and the 38 local samples when `CODEX_SAMPLE_DIR` is set | no command decides "every file PCGen loads" | — |
| D-13 | The sample files' names are not written in this package; it says "the 38 local samples" | STC-45 E1.6: no sample name or content enters the repo or a receipt | STC-45's row 8 wording, which named two |
| D-14 | **An unruled scout question takes the scout's stated default**, recorded once, in `epic-breakdown.md`, on its card, flagged as a lead default. No other package file restates it. Two classes do not default and go to the operator: a change to what the printed sheet shows on every Pathfinder character (§7 Q-4), and a place where the printed rule and PCGen disagree (§7 Q-5). Both known cases were ruled on 2026-12-06 (§7.4 – §7.8); a new case of either class still goes to the operator | 26 scout plans hold more than 30 open questions; the operator ruled the first 11 one by one | stop every card on its question |
| D-15 | Where a scout plan and an operator ruling disagree, the ruling wins. Known case: E4.12's plan puts the figurine as "Carried"; §2.8 says items in no set stay Not Carried | — | — |
| D-16 | The Starfinder census `card` column keeps `E6.4`. Each card strikes its own `GAP_CARDS` line: E6.5 `skill ranks`; E6.4a `cannot pick`; E6.4b `cannot change`; E6.MC the two that hold 0 rows today (`gate not enforced`, `count not enforced`) | no churn in the census; an empty `GAP_CARDS` makes a returned gap fail the test | rename the column to E6.4a and E6.4b |
| D-17 | **The name control is a gate, not a card.** Every merge check, E0.MC first, runs `git diff origin/develop...origin/tranche-47 \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes` (0 hits in 287 lines today). The per-cycle audit runs it on the card's own commits. STC-46 owns `scripts/name_term_guard.py`; STC-47 never edits it or its folder list | the folder scan covers only STC-46's five folders; a card that runs one command adds a board row and no mechanism | edit the folder list (STC-46's file) |
| D-18 | C1 changes every live line that names a passed or wrong retirement version: the 22 lines of `scope-draft.md §2` (two are schema descriptions that still say 0.46) and the comment in `apps/desktop/src/update/parseUpdateManifest.test.ts`. It also writes `docs/architecture/release-pipeline.md` | the scope's first command saw only 16 lines in `scripts` | — |
| D-19 | **The pointer rule.** `docs/stc/current-release.json` is set by the package that merges last; 0.47 never goes back to 0.46. C1 sets it to STC-47's notes; E7.2 checks it again after any rebase on `develop`. If STC-47 merges first, STC-46's E7.2 must not set it back: the lead tells the STC-46 lead session with the request of §8.4. "The higher version wins" is not carried: STC-46 wrote it for a branch of its Q-7 that no longer applies | Run 0 is merged, so 0.46.0 is the base | — |
| D-20 | Cargo limit 3 on the box, shared with STC-46; not 4 | 3 is the value in `scripts/run_tests.sh` and STC-46's prefix; the 4 of 2026-11-13 was a grant for one run | ask for 4 |
| D-21 | The closing DoD row ("every row holds and every card is complete") is the last row, 13, not 11 | rows 11 and 12 came from other findings, and the closing row must cover them | row 11 |
| D-22 | E4.MC's acceptance is this package's gate G-E4 and DoD rows 1 – 6 | the moved text points at STC-45's gate and rows 7 – 12 | — |
| D-23 | The closure sweep gate allows the main checkout, the release check's tree and other bundles' trees; it asks for 0 lines that match `stc47-` or `stc-47-intake` | the lead tree is itself a worktree, so "`git worktree list` prints 1 line" can never hold | — |
| D-24 | **The name gate after §7.1.** Lead default, set 2026-12-06 because the answer leaves the file list open. The name may stand only in: files under `tests/fixtures/pcg_characters/` (the committed build and its difference rows); `tests/fixtures/desktop_wire/starter-seed-list-wire.json`; `apps/desktop/src-tauri/src/character_hub.rs`; `apps/desktop/src-tauri/src/print/print_smoke.rs`; `apps/desktop/src/testSupport/starterSeedListWire.ts`; `apps/desktop/src/characterHub/buildCharacterHubListSurface.test.ts` (the files of E4.12's `spine.json` list where a seed's display label stands today); the seed JSON under `apps/desktop/src-tauri/src/` whose file name holds `starter`; `apps/desktop/scripts/ui-smoke/spec.json`. The name must stand in that seed JSON. The name guard still refuses every guarded name (D-17). If E4.12 needs the name in another file, it returns `declined` and the lead widens this list here, with the reason | the answer allows one name on one character; a file list is what a command can check | a line-level check (no command decides which line "is" the character) |
| D-25 | **Who writes the Q-5c rows.** Lead default, set 2026-12-06. E4.13d writes the 2 `ruled` rows of §2.11 through its fold, as E4.13n5 does for the other six; E4.13n5 does not take them | E4.13d owns the 2 rows (`MECH E4.13d`, armour-or-load-slows-speed) | move them to E4.13n5 |
| D-26 | **C1's test log in branch history.** Lead ruling, 2026-12-07 (run A1 stop). Commit `ea3513fa5d` on `stc47/c1` added a test log that echoed names the tree already holds; `be84562106` deleted it. No rewrite and no force-push: the operator's rule of 2026-12-05 is "new work only, no history rewrite". The merged tree holds no log, and the name guard reads the tree. No card commits a raw test log again; a receipt quotes the one result line. |
| D-27 | **Census scripts take their package paths as arguments.** Lead ruling, 2026-12-07. `monster_class_census.py` and `trait_census.py` find no package folder by glob and hold no package name: `--tsv <path>` (both) and `--book-census <path>` (trait census) are required arguments. The acceptance command passes the paths. No line is added to `scripts/package_name_guard.py`. The note of run A2 wins over the card text. |
| D-28 | **E0.2's population is 93 files, not 94.** Lead ruling, 2026-12-07. The operator file is one of the 38 local samples (E0.2 build, run A1: 55 committed + 38 samples = 93 distinct). `--operator` is optional; `--check` prints `files read: 93 of 93` and `operator file not given` when it is absent, and that is a pass. |
| D-29 | **E0.4's acceptance is split at the fold.** Lead ruling, 2026-12-07. At the card head: the `awk` clause prints 0 and the three per-shape tests pass. After the `diff` fold, the close step checks the root gate, the desktop comparison tests and `difference-count.txt` >= 10735. `python3 scripts/slow_tier.py run desktop` (277 listed tests, 55,183 listed seconds: E0.4 fix, run A1) is replaced by the desktop comparison tests alone, run with `--include-ignored` through the door. |
| D-30 | **`npm test` through the door installs first.** Lead ruling, 2026-12-07. A guest holds no `apps/desktop/node_modules` (C1 build, run A1). The command is `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm ci && npm test'`. |
| D-31 | **The close step's checks, made exact.** Lead ruling, 2026-12-07 (run A2 stop). (a) The stale-verify check reads the card's own files: `git diff --name-only <verify sha>..HEAD -- <the card's Files list>` prints nothing. Other cards' merged work and a fold's fixture files are not a stale verify. (b) `verify.json` holds one row per test run; a shell `test` clause of the acceptance chain needs no row when the chain's last line is recorded. (c) "On the branch" is `git merge-base --is-ancestor <closing sha> origin/tranche-47`, exit 0, after `git fetch`. The note of a run wins over the stage text until the text is regenerated. |
| D-32 | **The name gate reads the net diff.** Lead ruling, 2026-12-07 (run A5 stop, E0.MC). The gate of D-17 is now `git diff origin/develop...origin/tranche-47 \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes`. The history scan printed 24 hits on 20 lines of 2 pushed commits: 19 lines of the C1 test log (D-26: no rewrite) and 1 line of `epic-breakdown.md`, now reworded. The gate still fails on any guarded word that a card leaves in the tree. The one PR to `develop` (E7.5) is a **squash merge**, so the 2 old commits do not reach the history of `develop` | the operator's rule of 2026-12-05 forbids a history rewrite; a gate that can never exit 0 stops every merge check | a rewrite and a force-push; a skip list of commit ids |
| D-33 | **E4.1 gets the `diff` fold.** Lead ruling, 2026-12-09 (run B2 stop). The card closes rows of the committed difference lists (its receipt: 94), but its board row held only `data`, so the run script ran no fold and the close step found the rows still listed. Tokens are now `data`, `diff` (fold) | a card that removes difference rows needs the fold to write the lists and `difference-count.txt` | the close step writes the lists itself (two writers of one instrument) |
| D-34 | **E4.7 gets the `hub` token** and `apps/desktop/src-tauri/src/character_hub.rs` in its file list, for the 4 tests that name the renamed records (its prepared `artifacts/epic_4/e4.7/hub-tests.patch`). Lead ruling, 2026-12-09. Two of the 4 tests are slow-tier and run with `--include-ignored` | the rename is not done until every test that names a record passes; `FILES YOU OWN` must be closed under the change | a later hub card applies the patch (the branch stays red until then) |
| D-35 | **E4.13n3 builds the Starfinder twins.** Lead ruling, 2026-12-09. Its population is one Starfinder build, and no Starfinder surface shows a player-made item. The card gets the `print` token, `print/layout/sf1e.rs`, the Starfinder sheet component and the Starfinder hub DTO producer; it shows the item, whole and wrapped, on the Starfinder sheet and the Starfinder print, with a test each | a magnitude is not wired until it moves on the twin the player reads (`AGENTS.md`); the acceptance says "the sheet and the print" | a new board card for the Starfinder surfaces (changes the 58-card spine in mid-run) |
| D-36 | **E6.4a may write `src/rules_core/sheet_rule.rs`** (`offer_option_includes` and the held-set pre-check), under the `classcore` token, cargo `all`. Lead ruling, 2026-12-09. The rule it asked for stands: while a candidate that is not yet held is tested, its own contributions count only to a variable that the candidate itself declares. It must run the root `cargo test --locked --no-fail-fast` sweep, the Starfinder census, the Pathfinder census and the comparison, and both refuters read that diff | 1 of 16 drone rows (`never offered`) cannot close without it; no lane owned the file | leave the row open (an open row in the DoD) |
| D-37 | **E4.1 is complete with 2 rows left on the list, because E4.13h owns them.** Lead ruling, 2026-12-09. The rows are `pf_Cleric classlist.cleric.blessweapon` and `pf_Cleric classlist.cleric.heatmetal`. Their mechanism is `class-list-spell-codex-lacks`, and `artifacts/epic_0/e0.3/mechanisms.tsv` names E4.13h as its owner (Run C). The close check "0 rows of the card" reads the owner map, not the row key | the E4.1 close of run B3 stopped on these 2 rows (`awk '/classlist\./{n++} END{print n}' tests/fixtures/pcg_characters/differences-sheet.tsv` prints 2); both are domain grants, outside the card's width (D-14 Q1 (a)) | a fix stage in E4.1 for a conditional grant (that is E4.13h's work) |
| D-38 | **E4.13n2 gets the `sheet`, `adapter` and `print` tokens.** Lead ruling, 2026-12-09. It writes `apps/desktop/src/characterHub/CharacterSheet.tsx` (the Skills panel shows a line for each specialty), `apps/desktop/src-tauri/src/character_custom.rs` (a worn custom item aimed at one specialty adds to that row) and `apps/desktop/src-tauri/src/print/blocks/skills.rs` (Show the math prints the key ability of a specialty). Each change has its own failing test first | run B2 built the engine, hub and dialog; the 3 twins the player reads were outside its tokens | 3 new cards (the same code, three more queues) |
| D-39 | **E4.13n4 gets the `map` and `hub` tokens and cargo `all`.** Lead ruling, 2026-12-09. It writes `crates/codex-ingest/src/pcg_import/map.rs` (a trait line of the import becomes a selected trait when the engine holds the trait; else it stays a custom feat as now), the trait pool, the reference catalog and the corpus bundle that a new book folder reaches. The record carries no description text (D-5) | the importer never writes `selected_traits`, so the row `pf_Paladin initiative 3 1` cannot close with `data` alone | give the mapping to a new card |
| D-40 | **A fold that changes no file is a fold that ran; E6.MC is complete.** Lead ruling, 2026-12-10. The fold stage of run B5 made the census again at `1bf6d79691`, found 0 rows of the card left and made no commit, because no file changed. The close stage looked for a fold commit and stopped. The close stage's own checks passed: 0 gap rows of 285 (awk over `artifacts/epic_6/sf-choice-census.tsv`), `GAP_CARDS` has 0 entries, `git diff --name-only 3a681a5bbc..origin/tranche-47 -- src apps crates data` prints nothing, the verify shows 53 of 53 stages, the name gate prints 0 hits | the close check reads "a fold commit exists"; the true condition is "the fold ran at the merge head" | a second fold run to make an empty commit |
| D-41 | **Operator answer 1 (§7.11) reaches every row where the printed rule shows that PCGen departs from it.** Lead ruling, 2026-12-11, open to the operator's overturn. The operator's words were general: "keep our numbers if pcgen looks to be incorrect". Each such ledger row cites the rule text (book and rule) beside "answer 1, decisions.md §7.11". Where PCGen is right, the row is engine work and is not ruled. The G1 check and E4.13n5's acceptance accept a ruled row that cites answer 1 | batch 2 ruled 137 rows under answer 1 (`triage-run-2.md` §2.2); the G1 awk allows only Q-E1.7-2/4/6/8/9/10 and Q-5c and prints 137 | keep answer 1 to its first 10 rows and build PCGen's departures into the engine |
| D-42 | **A weapon copy takes half Strength on damage only when its hand is recorded as the off hand.** Lead ruling, 2026-12-11, open to the operator's overturn. A copy with no recorded hand (a weapon bought beside another) is a weapon swung alone: full Strength on its own line, as the two-weapon ruling gives it no attack penalty. A copy the file or the player puts in the off hand keeps half Strength | review-run-2 N-3: a bought dagger beside a longsword reads half Strength; 2 hub tests red; the 14 off-hand rows batch 2 closed come from files that record the hand | half Strength for every second copy; or full Strength for every line and 14 ruled rows |
| D-43 | **The wizard's specialist slot follows the file.** Lead ruling, 2026-12-11. A file that names no school is a universalist and has no specialist slot. A file that names a school has the slot; if PCGen leaves it out, the row is a ruled row under D-41 | 2 rows `casting-total-unattributed` (`triage-run-2.md` §2.2) | ask the operator |
| D-44 | **Batch 3's converter packet may write `data/corpus/**` for the Celestial Armor `.COPY=` record, through its generator only.** Lead grant, 2026-12-11 | 9 rows `armour-and-shield-lines`; the record lost its EQMOD (`triage-run-2.md` §2.1) | a hand edit of the corpus file |
| D-45 | **The name gate allows one generated record path.** Lead ruling, 2026-12-12. The gate's 2 hits on `data/starfinder-1e/sheet_rules/armory/equipment_modifier/ (the one record the E5.1 receipt names)` are a medical abbreviation in a source record's own name, not a brand. The guard gets one allow entry for that exact path, with a unit test. A rename would change the record id | card E5.1; `triage-run-3.md` §3.2 | ask the operator; or rename the record |
| D-46 | **A kit's price is the price its text prints.** Lead grant, 2026-12-12. Batch 4's converter packet may write `data/corpus/adventurers_armory_2/**` through its generator only. A record with price 0 whose text states "Price N gp" takes N. A record with no printed price goes on the price census's list with its reason | 18 rows of price 0; 2 failed test lines (`triage-run-3.md` §1 #8) | a hand edit of the corpus file |
| D-47 | **Every owned weapon copy has a weapon line.** Lead ruling, 2026-12-12. A weapon stowed on a mount or in a container gets a "carried, not in hand" line, one line per place the file lists it. PCGen prints a line for every owned weapon and no printed rule says otherwise | about 30 rows (`unowned-3.md` §J option a; `triage-run-3.md` §2.2) | a comparison rule that skips such lines |
| D-48 | **Two-weapon rows need a recorded off hand.** Lead ruling, 2026-12-12, the twin of D-42. With no recorded off hand the sheet prints no two-weapon rows for the pair | `review-run-3.md` R3-3 | half Strength on the placed copy |
| D-49 | **The same record name in two books: the newest printing wins; the Core Rulebook stays first.** Lead ruling, 2026-12-12, from the standing supersession ruling. The packet first counts the names whose answer moves. If more than 20 names change a number, it stops and reports the list | `review-run-3.md` R3-6; 1 failed test (`triage-run-3.md` §1 #7) | fix only the one record |
| D-50 | **Card E4.4's acceptance reads "0 refused".** Lead ruling, 2026-12-12. The `STILL_REFUSED` list no longer exists, so the clause "2 lines in `STILL_REFUSED`" becomes "no committed character is refused" | `triage-run-3.md` §3.2 | — |
| D-51 | **D-49 is narrowed to feats.** Lead ruling, 2026-12-13. The count gave 62 names that change a number (`artifacts/batch_4/closeout-run-4.md` §2), over D-49's limit of 20. For a feat name in two books that are not the Core Rulebook, the newest printing wins (1 name moves a number: Aquatic Combatant, +2 Swim). Every other kind keeps today's order. The other 61 names go to STC-48 as one card (§7.13) | 1 red test (`triage-run-4.md` §1 #1) | apply to all 62 names |
| D-52 | **A book with no race record is not a race book.** Lead ruling, 2026-12-13. The book onboarding check must not ask for a race-list entry for a book whose data holds no race. Card E4.11's acceptance stays: the check exits 0 | `triage-run-4.md` §3.2 E4.11 | put the book in the race list |
| D-53 | **The three high findings of review 4 are fixed in STC-47.** Lead ruling, 2026-12-13, from §7.13 ("a high review finding does not move"). R4-1 (one load for the whole sheet), R4-2 (a stowed item is not worn), R4-3 (the class armour gate reads the armour's proficiency weight). R4-4 and R4-6 go with them. R4-5 and R4-7 to R4-12 go to STC-48 | `review-run-4.md` §2 | — |

## §4 Cards added, split or renamed

58 cards against STC-45's 28 moved plus the chore, instrument, monster, Starfinder and closure cards.

1. **E4.13l → E4.13l1 and E4.13l2.** The two files wait on different epics (E5.4; E6.4a) and write different files.
   E4.13l1 clears the 381 `pf_goldielocks` rows after E5.4. E4.13l2 owns the drone file import (D-7) and its 60 rows.
   The scout plan `E4.13l.md` serves both.
2. **E4.13n → E4.13n1 to E4.13n5.** One card held three code fixes, one data add and six `ruled` rows. E4.13n1 is
   Q-E1.7-1 (attack lines, 90 rows; after E4.13c, which changes the same lines). E4.13n2 is Q-E1.7-3 (one skill per specialty;
   it changes the saved shape, so it has an old-save test and a new-save round trip; before E4.13b). E4.13n3 is Q-E1.7-7
   (the whole name; after E4.9, same code). E4.13n4 is Q-E1.7-11 (D-5). E4.13n5 is the six `ruled` rows, late, because
   they sit beside rows E4.13d, f, h and j change. Each of n1 to n4 has its own failing test first.
3. **E4.13o, E4.13p, E4.13q are new** (D-8). No scout plan exists; each starts with a read-only scout step.
4. **E0.4 is new** (D-10). **E5.4 is new** (D-2). **E6.4 → E6.4a and E6.4b:** the drone (16 rows) and the ability
   increase (1 row) are two mechanisms with different saved shapes; STC-45's E6.4 took six attempts.
5. **E7 has five cards, not two:** E7.1 scan, retrospective and sweep (gate); E7.2 release notes and pointer; E7.3
   architecture docs; E7.4 graphify, last; E7.5 PR, merge and the publish watch (`gate`). Standing rules
   `stc-closure-includes-the-sweep` and `graphify-runs-against-final-repo-state`.
6. **DoD rows 1 – 6 against STC-45's rows 7 – 12.** Restored, not cut: the local samples (row 2, with D-13's
   wording; the escape "names a book that is STC-47's" now reads "a book that STC-48 item 2 owns"); "no Languages or
   Biography custom feat" (row 4); "the book census is committed with its per-book counts" (row 5); "built in PCGen,
   imports, custom entries listed, exception written" (row 6). Changed: row 1 names the `ruled` rulings (six; seven since §7.7) and what is not
   compared; row 3 is bounded (D-12); row 6 named the character by function (D-4), and since §7.1 names it under the
   2026-12-03 exception.
7. **E4.13 (the parent) no longer cites closed STC-45 cards.** It is `complete` when every row of E0.3's table has
   an owner, every owner card is `complete`, and the committed count reads 0.
8. **E6.5's acceptance gains creation** (§1.7): the level-1 ranks are asked at creation; a test gives 2 ranks in
   Profession (Dancer) at creation and then takes a battleflower archetype; one UI smoke row for creation and one for
   the sheet; the 10 skill-rank census rows are `ok`.

## §5 Execution model (LEAD default on the operator's instruction §1.9)

1. **The lead runs with ultracode on and dispatches every wave as a Workflow script.** The lead is the orchestrator
   only: it writes no code path. The script reads the board at run time.
2. **Fan out as wide as the machine allows.** A card is dispatched when every `Depends on` is `complete`, its lane
   is free, its tokens are free and a build slot is free. Lanes are in `kanban.md`; cards in one lane run one after
   another; cards in different lanes run at the same time. Read-only work (scout refresh, re-derives, reviews) takes
   no lane, no token and no build slot.
3. **Build slots.** At most 3 cargo processes on the box, shared with STC-46 (D-20), plus one run on each of
   `test-01` and `test-02`, all through `scripts/run_tests.sh`. The door never waits for a guest.
4. **The model is set on every `agent()` call, on the same line.** Check before launch:
   `awk '/agent\(/ && !/model:/' docs/stc/stc-47-pcgen-import/artifacts/cycle_0/workflow.js` prints nothing.

   | Tier | Work |
   |---|---|
   | `fable` | every merge check (`*.MC`), E4.13 (the parent gate), E7.1, E7.5; the plan stage of five cards (E4.4, E4.10, E5.1, E4.13n1, E4.13l2); every re-plan. `opus` once Fable is retired |
   | `opus` | implementation and debugging; the two refuters (criterion, damage) of every `opus` or `sonnet` card, the four that are not code cards (E0.P, E7.2, E7.3, E7.4) included. Each is read-only |
   | `sonnet` | well-specified mechanical work: C1, E0.1, E0.2, E6.4b, E4.13n5, E7.2, E7.4; every scout refresh; every fold; every wait on a long run |
   | `haiku` | the board read; the close stage (receipt check, inventory render and check, board row, retro files, the push). Never a card. Never a wait on a long run, never a verify, never a version or config change |
   | `lead` | C0. Never dispatched |

   This table and `workflow-instruction.md §2` Tiering say the same thing. Counts:
   `python3 -I -c "import json,sys,collections as k;print(k.Counter(x['tier'] for x in json.load(open(sys.argv[1]))['cards']))" spine.json`
   (in this folder) prints opus 43, sonnet 7, fable 7, lead 1, of 58 cards.

5. **Tokens: one holder at a time, for the whole card.** A token is a set of files that cards of different lanes
   write. `spine.json` and `kanban.md` name each card's tokens.

   | Token | Files |
   |---|---|
   | `hub` | `apps/desktop/src-tauri/src/character_hub.rs`, `apps/desktop/src-tauri/src/race_catalog.rs` |
   | `adapter` | `apps/desktop/src-tauri/src/pf1_adapter.rs`, `apps/desktop/src-tauri/src/character_custom.rs` |
   | `sheet` | `apps/desktop/src/characterHub/CharacterSheet.tsx` |
   | `map` | `crates/codex-ingest/src/pcg_import/map.rs`, `catalog.rs` and `fixtures_tests.rs` in that folder |
   | `classcore` | `src/rules_core/pilot_compute/` `class_shared_core.rs`, `class_occult_and_psionic.rs`, `class_casting_tables.rs`, `multiclass_fold.rs`, `generic_class_chassis.rs` |
   | `data` | `data/**`, `src/rules_core/rules_catalog/golden_digests.txt`, `schemas/rules/rules_tables.schema.json` |
   | `print` | `apps/desktop/src-tauri/src/print/**`, `apps/desktop/src-tauri/src/pf_seed_render_hash.rs`, `apps/desktop/src-tauri/tests/old_save_loads_unchanged.rs` |
   | `builds` | `scripts/oracle_harness/make_build_characters.py`, `tests/fixtures/pcg_characters/builds.tsv` and the build folders beside it |
   | `gate` | `scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**` |

6. **The fold step: one holder, for the fold only.** A card that moves the comparison does its fix in its lane and
   does not edit the lists. Then one `sonnet` agent holds `diff`: it rebases on `origin/tranche-47`, runs both
   comparison tests once with `PCG_PARITY_OUT`, writes the two lists, the count, the table and the owner map from the
   dump, runs `check_difference_table.py`, and pushes. `diff` = `tests/fixtures/pcg_characters/differences-*.tsv`,
   `difference-count.txt`, the package's `artifacts/epic_0/difference-table.tsv` and `e0.3/mechanisms.tsv`,
   `scripts/oracle_harness/pcg_import_parity/explained*.tsv`. A rebase conflict in code returns `declined` to the
   card's own tier. `sfcensus` works the same way for `artifacts/epic_6/sf-choice-census.tsv` and `GAP_CARDS`.
7. **Two exceptions to file-disjoint lanes, each with its control.** (a) The comparison readers
   (`apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`):
   each E4.13 card adds its own reads; the fold rebases them. (b) `apps/desktop/src-tauri/src/sf_creation.rs`:
   E6.4a owns `discover` and the census builds, the lane `sf-sheet` owns the creation ranks and the two census rows;
   the `sfcensus` fold runs the census again.
8. **Appended files are not tokens.** `docs/testing/test-inventory.tsv`, `scripts/slow-tier.tsv`,
   `apps/desktop/scripts/ui-smoke/spec.json`, the `mod` and `generate_handler!` lines of
   `apps/desktop/src-tauri/src/main.rs`, `docs/governance/ogl-pi-blacklist.md` and
   `docs/governance/license-matrix.md` take one row or line from a card (and the `STILL_REFUSED` list of E4.4's
   test loses one line each to E4.13l1 and E4.13l2), in its closing commit, under the push
   protocol (fetch, rebase, push; never force). A rebase keeps both rows; a rendered twin is made again.
9. **A lane is one worktree and one writer.** Inside a lane the script takes the first card, in board order, whose
   dependencies are `complete`. Lane order is a priority, not a dependency.
10. **E0.P may narrow this plan with measurements. It may not widen it** (a lane split, a token dropped) without the
   lead's review recorded here.

## §6 Definition of Done: closing cards

`spine.json` (the planner's handoff) and `acceptance-and-verification.md` hold each row's one gate command.

| DoD row | Closing cards |
|---|---|
| 1 | E0.2, E0.3, E0.4, E4.7, E4.8, E4.9, E4.13, E4.13a – E4.13q, E4.MC |
| 2 | E4.1, E4.2, E4.3, E4.4, E4.13l1, E4.13l2, E5.4, E4.MC |
| 3 | E4.3, E4.4, E4.5 |
| 4 | E4.6 |
| 5 | E4.10, E4.11 |
| 6 | E4.12 |
| 7 | E0.1, E5.1, E5.2, E5.3, E5.MC |
| 8 | E6.4a, E6.4b, E6.5, E6.MC |
| 9 | C1 |
| 10 | E0.MC (the baseline), E4.MC, E5.MC, E6.MC, E7.1, E7.5 |
| 11 | E0.MC, E4.MC, E5.MC, E6.MC, E7.1 |
| 12 | E7.1, E7.4 |
| 13 | E7.1 (all but E7), E7.5. C0, E0.P, E7.2 and E7.3 close no other row; this row holds them |

## §7 The five questions, answered by the operator (2026-12-06)

The operator answered all five on 2026-12-06 from a pick-list. Each quote is the option the operator picked, word for
word. The replies are also in `progress.md ## Operator replies`. These are rulings on questions. **They are not the
go to launch** (`scope-draft.md §7`).

1. **Q-1, the third-party name on E4.12's starter character:** *"Keep the name"*. This **overrules** the lead default
   D-4. The exception of 2026-12-03 stands: that one name stays on that one starter character. The brand-name rule of
   2026-12-05 is otherwise unchanged. E4.12 uses the name and writes the exception as STC-45's card says. The name
   gate now allows that name in a fixed list of files and still refuses it anywhere else (D-24, G-6). No rename card
   is needed.
2. **Q-2, the Dragon racial class, the Gold Dragon race and its age kit (E5.4), so `pf_goldielocks` imports:**
   *"Yes, add it"*. Confirms D-2.
3. **Q-3, the drone companion file:** *"Onto its mechanic"*. With no mechanic, the drone is listed under "Import
   Errors". The by-design refusal of SD-42 is reversed for the import. Confirms D-7.
4. **Q-4, the Dodge part in the printed Armor Class box (8 parts, E4.13c):** *"Yes, print it"*. Confirms the
   default.
5. **Q-5a, a chosen spell's own caster level and DC (E4.13h):** *"Engine row per spell"*. Confirms the default: an
   engine row per held spell that prints the rule. A fix.
6. **Q-5b, multiclass base saves (E4.13k):** *"PCGen's way"*. Confirms the default. A fix.
7. **Q-5c, a fighter's speed in heavy armour (2 rows, E4.13d):** *"Codex's way, 30 ft"*. The 2 rows become `ruled`
   rows naming this ruling (§2.11). The operator's yes is given, so they no longer wait and E4.13d is not
   `blocked-escalated` for them. DoD row 1's list, D-11, G-1's regex and `spine.json`'s `gate_command` now take
   `Q-5c`.
8. **Q-5d, the Cloak of the Manta Ray's natural armour (E4.13j):** *"PCGen's way"*. Confirms the default: the bonus
   prints as its conditional line and is not added. A fix.

| ID | Question | Lead default (before) | Operator's pick | Effect |
|---|---|---|---|---|
| Q-1 | Does the exception of 2026-12-03 (one third-party character name on a starter character) still stand under the brand-name rule of 2026-12-05? | No: name it by function (D-4) | "Keep the name" | overruled (§7.1) |
| Q-2 | Is the Dragon racial class, with the Gold Dragon race and its age kit, in STC-47 so that `pf_goldielocks` imports? | Yes (D-2) | "Yes, add it" | confirmed |
| Q-3 | Does a drone companion file import onto its mechanic, or as a character of its own? | Onto its mechanic (D-7) | "Onto its mechanic" | confirmed |
| Q-4 | E4.13c adds a Dodge part to the printed Armor Class box (8 parts, not 7). Print it? | Yes | "Yes, print it" | confirmed |
| Q-5a | A chosen spell's own caster level, DC, times and unit (106 rows, E4.13h, *scout*) | an engine row per held spell | "Engine row per spell" | confirmed |
| Q-5b | Multiclass base saves (22 rows, E4.13k, *scout*) | PCGen's way | "PCGen's way" | confirmed |
| Q-5c | A fighter's speed in heavy armour (2 rows, E4.13d, *scout*): PCGen 20 ft, the rulebook 30 ft | Codex's way, needing a yes | "Codex's way, 30 ft" | ruled; §2.11 |
| Q-5d | The Cloak of the Manta Ray's natural armour (E4.13j) | PCGen's way | "PCGen's way" | confirmed |

Row counts are the scouts', not re-run.

### §7.9 Q-6, asked 2026-12-09 (run B2, card E4.2): the Sentinel's Fortitude save

The pinned PCGen data states the Sentinel prestige class's Fortitude save two ways: its save formula says good, and its `ClassSavePoor_Fortitude` line says poor. 10 within-level rows of E4.2 waited on it. The lead asked the operator with three options (good; poor; leave Sentinel out of class mixes) and recommended good. **The operator: "1" (good).** The Sentinel's Fortitude save is good. The lead did not look up the printed table; the recommendation said so.

### §7.10 Operator ruling, 2026-12-10: step back, generic fixes first, one full test run for all causes

The operator saw 4 cards close in about 24 hours (board 14 of 58 on 2026-12-09, 18 of 58 on 2026-12-10; the board check in `artifacts/cycle_0/gen_workflow.py --rows`). The operator's words:

- "let's definitely take a step back and do the data scan for generic fixes."
- "instead of doing a fix for a cause, then a test, then another fix - can we implement all the causes fixes at once and then run our test suite? Doing a full regression test on each cause seems like overkill. I feel like we can rely on unit tests for each cause, then run the full suite and re-evaluate."

What follows from it:

1. Runs B4 and B5 were stopped by the lead on 2026-12-10. All lane trees were clean; the work of each card is on its `origin/stc47/<id>` branch.
2. A read-only scan (`wf_fab10cba-c12`) classifies each mechanism of `artifacts/epic_0/e0.3/mechanisms.tsv`: data, one generic mechanism, hand code, ruling, or done. Its files are in the run handoff folder `stc47-handoff/scan`.
3. The per-card full regression is replaced: each cause fix is proven by its own unit tests; the full suite runs once after all fixes are merged; the difference table is made again once; then the lead and the operator re-evaluate. The package text (board, close checks, workflow-instruction) changes after the scan returns and the operator has seen its plan.

### §7.11 Operator answers, 2026-12-10: the scan's plan and its 3 questions

The scan returned (`artifacts/batch_1/plan.md`, `plan-class.tsv`): of 69 mechanisms and 10,298 rows, 33 mechanisms (9,179 rows) close by a shared mechanism, 17 (749) by data, 16 (356) by hand code, 2 (10) need a ruling, 1 (4) is built (`awk -F'\t' 'NR>1{c[$5]++;r[$5]+=$3} END{for(k in c)print k,c[k],r[k]}' artifacts/batch_1/plan-class.tsv`). The row figures are upper bounds: a new row closes a difference only when its value equals PCGen's.

The operator's answers:

1. **Q1 (10 rows: thrown and splash Strength, domain spells in the class list):** "keep our numbers if pcgen looks to be incorrect". So each of the 10 rows is checked against the rule text. Where PCGen departs from the rule, Codex keeps its figure and the row is a ruled row. Where PCGen is right, Codex changes.
2. **Q2 (166 rows: a feat a worn item grants):** "show it as granted". The sheet shows a granted feat line that names the item; the feat is not added to the chosen feats; the comparison counts it.
3. **Q3 (442 rows: the monster file and the drone file):** "second batch".

**How the work runs from here (replaces the per-card pipeline for the open cards; ruling §7.10):**

- The open work is 10 packets partitioned by file (`artifacts/batch_1/plan.md` §3). A packet owns its files; no token locks. A packet is proven by its own unit tests and a build of the crates it touches. No per-packet full regression, fold, or refuter round.
- A packet writes no rendered or pinned file. The integration step writes those once.
- One integration step merges the packets, makes the difference table again once, and runs the full suite once. That run may be red on pins that moved as meant; triage names each failure as "moved pin" or "defect".
- The board rows stay as they are. A card is complete when every mechanism it owns (`artifacts/epic_0/e0.3/mechanisms.tsv`) has 0 rows in the regenerated table, or its rows are ruled rows, and the full suite is green. `plan-class.tsv` maps each mechanism to its packet.
- Never two Workflow runs at one time on the same files.

### §7.12 Operator ruling, 2026-12-11: a last card, E7.6

The operator: "I do want a final card added. After we get a successful merge to deploy along with a successful
build - i want to push that code to the tranche-48 and tranche-49 worktrees so that they start up-to-date."

- Card **E7.6** is added after E7.5 (`epic-breakdown.md`, `kanban.md`, `spine.json`). The board has 59 cards from
  this date (58 at authoring); texts that say 58 with "at authoring" stay as history.
- The lead reads "merge to deploy" as the merge of `tranche-47` into `develop`, and "successful build" as the green
  `publish-tester-release.yml` run that E7.5 watches.
- A tree with uncommitted work is not merged into (one writer per tree). On 2026-12-11 `tranche-48` held
  uncommitted files (`git -C .worktrees/tranche-48 status --porcelain | wc -l` printed 17), and `tranche-49` had no
  copy on `origin`.
- Wherever the package exempts E7.5 from a scan that runs before the merge (E7.1's scan, G-13's first clause), E7.6
  is exempt in the same way. The lead's last commit marks both `complete`.

### §7.13 Operator ruling, 2026-12-12: batch 5 moves to STC-48

Operator, verbatim: "Let's move batch 5 to stc-48. I want to get it started along with 49."

What it changes (the lead's reading; the operator may overturn each line):

- **Batch 4 is the last batch of STC-47.** STC-47 closes after batch 4, when the full suite is green.
- **The rows that batch 4 leaves go to STC-48.** The list is the "batch 5 work list" of the batch-4 triage
  (`artifacts/batch_4/triage-run-4.md` §4, written when batch 4 ends). It is copied into
  `forward-scope-register.md` here and into the STC-48 package as a new epic, with the row count of each mechanism
  and the command that gives it.
- **A card with rows left closes as "moved".** Its done part stays in STC-47's record. Its open part becomes a card
  of STC-48 that names the mechanism, the rows and the owner file. No row is dropped and no row is ruled only to close
  a card. This replaces, for these cards only, §7.11's "0 rows or only ruled rows" and
  `forward-scope-register.md` §7.
- **What does not move:** a red test, a high review finding, and the closure cards E4.MC, E5.MC and E7.1 to E7.6.
  STC-47 does not merge into `develop` with a red stage.
- **Start of STC-48 and STC-49.** Both start from the merged `develop`, after card E7.6 puts it into their trees.
  This ruling is the operator's "go" for both at that point.

### §7.14 Operator ruling, 2026-12-13: all remaining issues may move to STC-48

Operator, verbatim: "Anything you can do to reduce time? I am good with moving all remaining issues to 48."

What it changes (the lead's reading; the operator may overturn each line):

- **No more fix pass in STC-47.** What the tail's full run and its review leave goes to STC-48: difference rows,
  review findings of every severity, a check outside the suite that exits non-zero, and a UI smoke row that was not
  run. Each becomes a line of the STC-48 epic with its command. This widens §7.13 and replaces D-53 for anything the
  tail did not fix.
- **One thing cannot move:** a failure that stops the merge into `develop` or the build on three systems. The lead
  fixes that, and only that.
- **The closing documents are prepared while the full run goes** (retrospective, release notes, architecture
  pages), as drafts on their own branches. The order of §11 of `workflow-instruction.md` still holds for the gates.

### §7.15 Lead ruling, 2026-12-13: how a moved card is written

The lead's ruling under §7.13 and §7.14; the operator may overturn each line.

- **A moved card is written `complete` on the board.** `moved` is not a board status word, and the dispatch script
  reads `complete` on dependencies. Its receipt cell in `kanban.md`, or its line in `receipts.md`, says
  "moved to STC-48 <packet>" with the rows left and the command that counts them (`LEFT <id>`,
  `artifacts/tail/triage-run-5.md` §3.2).
- **The difference count stays 436 in the committed file** (`cat tests/fixtures/pcg_characters/difference-count.txt`
  -> 436). Each acceptance clause that says "count 0" is read as "0 rows not moved": every one of the 436 rows belongs
  to exactly one STC-48 packet (`awk -f part.awk` over the table prints no `UNASSIGNED`; `triage-run-5.md` §4).
- **The tail review's findings move to STC-48 under §7.14**: T-1 (high: a mutation's response computes the Armor
  Class from the second load), T-2, T-3, T-4, T-5 and T-6 (`artifacts/tail/review-run-5.md` §2). They are packet R11
  of the STC-48 epic, with T-1 first in its list (`forward-scope-register.md` §8; `../stc-48-intake.md` item 4).
- **The five run gaps** of `triage-run-5.md` §3.3 (E4.4, E4.5, E4.6, E4.7, E4.12: UI smoke rows not run for want of
  Xvfb, local sample reads not done for want of a sample folder) move as packet R10. Their cards close as moved.

### §7.16 Operator ruling, 2026-12-13: the release check is stopped

The operator, verbatim: "1. Wrap it up. I wanted to start the next two runs last night." Option 1 was: stop the
release check now and go on; it is written down as not finished and moved to STC-48.

- **The release check passed 40 stages with 0 failed and was stopped in its slow stage**
  (`grep -cE '^    PASS' $HOME/cargo-target/stc47-handoff/closure/release.log` -> 40). It is not finished.
- **It moves to STC-48 packet R10 with the defect it found:** every release check leaves its own tree dirty (verify.sh
  emits its retro event into the release tree, so the next release check refuses). The fix text is in
  `forward-scope-register.md` §8 R10 and `../stc-48-intake.md` R10.
- **The three UI smoke rows** (`import-errors-section`, `import-report-decline`, `load-restore-starter-characters`)
  were tried on this box and did not run: the app launched but no UI probe report arrived in 180 s. They stay in R10.
- **Card E7.4 (the graph)** runs after the merge and is recorded by a docs pull request, as STC-46 did.
- **Card E7.1 closes** with the release part moved.

## §8 The cross-bundle rule with STC-46

1. **Who rebases.** The second package to merge into `develop` rebases on `origin/develop`. Each merge check
   (`*.MC`) tests whether `tranche-46` has merged (`git merge-base --is-ancestor origin/tranche-46 origin/develop`)
   and rebases `tranche-47` when it has.
2. **Shared files and the rule for each.**

   | File | STC-46 writes | STC-47 writes | At the second merge |
   |---|---|---|---|
   | `apps/desktop/src-tauri/src/main.rs` (`generate_handler!`) | its commands (E5) | one command (E4.5) | keep both lines |
   | `docs/testing/test-inventory.tsv`, `test-inventory.md` | rows added and changed | rows added | keep both; `python3 scripts/test_inventory.py render`, then `check` |
   | `scripts/slow-tier.tsv` | rows, if any | rows | keep both; `python3 scripts/slow_tier.py check` |
   | `apps/desktop/scripts/ui-smoke/spec.json`, `docs/testing/ui-smoke-inventory.md` | rows (E5) | rows (E4.2, E4.5, E4.12, E6.5) | keep both; `node apps/desktop/scripts/ui-smoke/render-inventory.mjs`; never merge the rendered file by hand |
   | `apps/desktop/src-tauri/src/print/**` | one pack layout entry (E6) | the Pathfinder blocks (E4.12, E4.13b, c, h, n1, E5.3) | keep both |
   | `apps/desktop/src-tauri/Cargo.toml`, `Cargo.lock`; the root `Cargo.lock` | crates added (E2, E3, E5) | the version line (C1) | keep both; `cargo metadata --locked --format-version 1 >/dev/null` exits 0 in each workspace |
   | `docs/stc/current-release.json` | its notes (E7.2) | its notes (C1, E7.2) | D-19 |
   | `scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**` | E7.5 (`gate`) | C1, E4.2, E7.5 (`gate`) | each run holds its own `gate` token; keep both |
   | `docs/architecture/**` | closure pages (E7.3) | closure pages (C1, E7.3) | keep both |
   | `scripts/name_term_guard.py`, `scripts/files_you_own.py` | owner | reads only | — |

3. **STC-47 writes none of** `src/saved_character/mod.rs`, `LandingScreen.tsx`, `README.md`, `crates/codex-pack/**`,
   `crates/formula-sheet/**`, `docs/packs/**`
   (`grep -lE 'saved_character/mod|LandingScreen' $S/artifacts/epic_4/scout/*.md | awk 'END{print NR}'` prints 0).
4. **Launch precondition (C0).** STC-46's shared list (`../stc-46-rule-packs/epic-breakdown.md §0`) names neither
   `print/**` nor `spec.json`, and STC-46 stops when another package writes there
   (`../stc-46-rule-packs/risks-and-open-questions.md`). Up to 13 of 26 scout plans name a print block
   (`grep -lE 'print/blocks/(core|spells|gear|notes)\.rs' $S/artifacts/epic_4/scout/*.md | awk 'END{print NR}'`; some
   only read it) and 4 of 26 name `spec.json`. STC-47 does not edit STC-46's files. The lead asks the STC-46 lead
   session to add both to its list, or the operator rules. C0 does not pass until one of the two is recorded in
   `progress.md`.
5. **STC-46's state, measured.** As of `origin/tranche-46` `e3b1a6243a` (2026-12-06; the branch moves): 198 changed paths against `develop`, 0 under
   `data/` (`git diff --name-only origin/develop...origin/tranche-46 | awk '/^data\//{n++} END{print n+0}'`). C0 and
   every merge check run it again.

## §9 Standing rules carried

`workflow-instruction.md §12` holds them: one writer per tree; never `git stash`; RED before dispatch; zero tests is
a fail; every figure with its command and denominator; counts by `awk`; a test adds its inventory row and is named
by what it guards; no package name in code; no third-party game name in new work; the PCGen checkout only through
`$PCGEN_CORPUS_ROOT` and `$PCGEN_REPO_DIR`; print the rule, do not simulate; the 7-day rule; a wait has an existence
check and a limit; the closure includes the sweep; graphify runs last; done is every gate **and** every card.

## §10 Corrections to the intake and to the first scope draft

| # | It said | The repo says | Checked by |
|---|---|---|---|
| 1 | The live count is `$S/artifacts/epic_1/difference-count.txt` (intake item 9) | No such file. The committed ceiling is `tests/fixtures/pcg_characters/difference-count.txt` (10735) | `git ls-files \| awk '/difference-count/'` |
| 2 | "the 112 rule rows" (intake item 9) | 107 (112 at E1.7; E3.15 removed 5) | the command of §2 |
| 3 | "About 40 cards (28 + 2 + 5 + 4 + 3)" | that sum is 42 and left out E7; the package has 58 | `scope-draft.md §6` |
| 4 | "16 lines in 4 files" is the retarget | 22 live lines in 7 files, plus one test comment | `scope-draft.md §2` |
| 5 | `pf_goldielocks` needs Sorcerer/Cleric (Arcane) | it also needs the Dragon class at 30 levels and the Gold Dragon race | the export's `CLASS` lines (D-2) |
| 6 | Rows 1 – 6 are STC-45's rows 7 – 12 "moved as written" | four clauses were dropped; restored (§4.6) | `sed -n 115,119p $S/scope-draft.md` |
| 7 | Shared with STC-46: `main.rs` and the test inventory | ten file groups (§8.2) | `sed -n 218,229p docs/stc/stc-46-rule-packs/workflow-instruction.md` |
| 8 | "27 of 285" open census rows | 27 of 219 choice rows; 66 of the 285 rows are not choices | `scope-draft.md §2` |
| 9 | E6.5 polices ranks and edits them on the sheet (moved text) | the ruling adds creation (§1.7, §4.8) | `../stc-47-intake.md` item 10 |

The intake itself is a tracked file outside this package. E7.1 files corrections 1 and 2 into it; no other card
edits it.

## §11 Review findings: where each was applied

All 45 confirmed findings of the 2026-12-06 review were applied (45 ids in the table below). Three were applied in a different form:
`dod-01` (D-21), `standing-name-guard-coverage` (D-17: a gate, not a card), and `coverage-naga-and-dragon-race-records`
(D-2 and D-3: the Dragon stays in, and E5.1 is generic).

| Finding | Applied in |
|---|---|
| figures-01, coverage-card-count-sum, standing-card-count | `scope-draft.md §3`, `§6`; §10 row 3 |
| figures-02, figures-07, dod-06 | `scope-draft.md §2`, `§4` row 1; §10 row 1 |
| figures-03, dod-08 | `scope-draft.md §2`, `§4` row 9; D-18 |
| figures-04, figures-05, figures-06, figures-08 | `scope-draft.md §2`, `§5`; §10 rows 2 and 8 |
| dod-01, standing-closure-epic-thin, coverage-closure-epic-short | `scope-draft.md §4` rows 12 and 13; §4.5; D-21, D-23 |
| dod-02 | `scope-draft.md §4` rows 2, 4, 5, 6; §4.6 |
| dod-03 | `scope-draft.md §4` row 8; D-16 |
| dod-04, dod-05 | `scope-draft.md §4` row 1; D-10, D-11 |
| dod-07 | `scope-draft.md §4` row 3; D-12 |
| dod-09 | `scope-draft.md §4` row 10 |
| dod-10, coverage-trait-count-no-gate | `scope-draft.md §4` rows 1 and 7 |
| dod-11 | `scope-draft.md §5` |
| dod-12 | `scope-draft.md §4` (the *new* marks) |
| coverage-goldielocks-needs-dragon-class, coverage-naga-and-dragon-race-records | D-2, D-3; card E5.4; §7.2 |
| coverage-489-rows-owned-by-closed-stc45-cards, coverage-e4-populations-moved | D-8, D-9; §4 items 3 and 7 |
| coverage-drone-file-import | D-7; §4.1; §7.3 |
| coverage-chance-savior-book-not-held | D-5, D-6 |
| coverage-e4.13n-one-card-holds-four-builds | §4.2 |
| coverage-e6.5-text-lacks-creation | §4.8; `scope-draft.md §3` |
| coverage-e4.mc-dod-numbers | D-22 |
| crossbundle-01, -02, -03, -05, -06, -07, standing-version-parallel | §8; D-19; `scope-draft.md §6` |
| standing-drizzt-name | D-4 (overruled), §7.1, D-24; `scope-draft.md §4` row 6 |
| standing-name-guard-coverage, standing-test-naming | D-17; `scope-draft.md §4` row 11 |
| standing-publisher-names | `scope-draft.md §5`; the cut quote in §1.4 |
