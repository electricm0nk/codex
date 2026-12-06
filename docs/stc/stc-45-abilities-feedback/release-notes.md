---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
tranche: 45
target_version: 0.45.0
date: 2026-12-06
status: final
---

# Campaign Codex 0.45 — Abilities Feedback

This release is the operator's feedback round on 0.43's choice screens. Every pick a class grants can now be made or
is printed as a rule; the app counts feats, ability pools, skill points, spells known and spells added to a
spellbook, and a Custom tab add raises a maximum with a note that prints. A pick can be taken more than once.
Containers keep their contents when dropped. Every weapon shows its to-hit, its iterative attacks and its range
bands. One Markdown editor replaces the old one in every text box. The Spells tab has a section per level, filters,
the spellbook cap, item spells and psionic powers, and a printed spell page with tick boxes. Starfinder gets an
Abilities tab. It does **not** finish the PCGen import: see "Not in this release". Figures are listed under
"Figures" as `R-n`, each with the command that produced it. Run the commands from the repository root.

## Summary

STC-45 built its instruments first: six censuses (E0.5 – E0.10) and a set of 55 test characters made in PCGen
with a comparison that lists every value our sheet prints differently (E1.1 – E1.7; R-4). Then it fixed what the
operator found: choice sites no player could reach (E2.1 – E2.4, E2.11), counts the backend did not police and the
two "ignore the count" switches (E2.5 – E2.8, E2.12, E2.13), repeatable picks (E2.9, E2.10), containers and the
weapon block (Epic 3), the note editor (Epic 5), the Starfinder Abilities tab (E6.1 – E6.4, E6.10) and the spell
surfaces (Epic 8). The board has 91 cards; this file is E7.2 (R-3). The import itself (Epic 4, 28 cards) and the
rest of Starfinder moved to STC-47 by the operator's ruling of 2026-12-05 (`decisions.md §15`).

## User-Visible Changes

- **Every class-granted pick is reachable (E2.1 – E2.4, E2.11; DoD row 1).** The class-feature census prints no
  `unreachable` row, and the code's list of unreachable cards is gone (R-5). A pick gated on a fact the
  character does not carry (alignment, deity, a companion's race) is open to pick and prints its rule (D-25).
- **Counts are policed in the backend; a Custom tab add raises them (E2.5 – E2.7, E2.12, E2.13; DoD row 2).**
  Feats, ability pools, skill points, spells known and spells added to a spellbook each stop at their maximum. A
  spell copied into a spellbook has no cap. An add on the Custom tab raises a maximum by its amount; many adds are
  allowed, and each add's note prints on the math sheet next to the amount.
- **The two count switches are gone (E2.8; DoD row 3).** `IgnoreFeatBudget` and `IgnoreAbilityBudget` are no
  longer in the UI, the print or new saves. A character saved with one still loads, keeps its picks, and shows as
  over its maximum (D-2). The only lines left that name them are the old-file reader's (R-6).
- **A pick can be taken more than once (E2.9, E2.10; DoD row 4)**, shows its count on the tab and the printed
  sheet, and counts once per copy where the rule stacks.
- **Containers (E3.1, E3.2; DoD row 5).** Drop keeps a container's contents inside it. Discard of a filled
  container asks "Empty first?" with Yes, No and Cancel. An emptied container joins its identical stack.
- **Weapons (E3.3 – E3.18, E3.7, E3.8; DoD row 6).** Every weapon shows its total to-hit and each iterative attack
  on the Weapons tab and the printed sheet (base attack steps; haste, two-weapon and natural attacks are not added,
  P-6). The damage and attack ability can change (class features, mythic feats, bows). Ranged and thrown weapons
  show their range bands; a thrown weapon has its second line; a firearm shows its touch bands, misfire and
  capacity; a bow's Strength penalty and a composite bow's −2 attack are shown; two weapons in hand each show
  their attack.
- **One editor (Epic 5; DoD row 13).** Every user text field listed in `decisions.md §8` uses one Markdown editor
  (MDXEditor). The campaign tabs keep wikilinks, image drop, autosave, the read-only limit and the byte round trip.
  CodeMirror is out of the source and of `package.json` (R-7). The printed bio and notes, the Custom record
  description and the GM's rest text render their Markdown. The bug report form keeps plain text boxes (D-8).
- **Spells (Epic 8; DoD rows 17, 18).** The add-spell window filters by level, school and domain (D-20). The
  Spells tab has one section per spell level and shows each spell's component codes; it does not split arcane
  from divine (D-17). A spellbook caster has two buttons ("Add to spellbook", capped; "Copy from a spellbook", not
  capped), per-day numbers and a mark on a spell not yet castable; a prepared caster without a spellbook gets
  per-day numbers and tick boxes (D-18). An Items section lists the spells an item gives, with uses per day.
  Psionic powers show on the spell surfaces (D-21). Casting rows were added for 5 held casters the surfaces missed
  (E8.7) and 17 casters the engine emitted none for (E8.8), and an archetype's granted casting class prints its
  spell rows (E8.11). The printed spell
  page shows, per level, the number per day with that many tick boxes, the number known for a caster who knows
  spells, each spell's component codes, and each item spell's rule with its boxes. The app has no screen for
  choosing the day's spells: it prints the rule.
- **Starfinder (E6.1 – E6.4, E6.10; DoD row 14 as amended).** Starfinder characters get an Abilities tab; picks
  can be made and changed, with gates and counts. The count override is an add of the Pathfinder shape (D-10).
  258 of the 285 Starfinder choice sites the census lists can be picked and changed; 27 cannot yet (R-8; see "Not
  in this release").

## Defects Fixed

- **Choice sites no player could reach** (E2.3: seven converter sites; E2.4: six engine-gate sites; E2.11: the
  Monk's vow gate). They now offer their pick or print their rule.
- **A redacted identifier lost its meaning** (E2.1, E2.2): it now keeps a neutral name, and the converter and the
  readers accept it.
- **Drop emptied a container onto the floor; Discard of a filled container gave no choice** (E3.1).
- **Ten casters had a known count no engine rule policed** (E2.12). The Psychic Detective gets its casting by the
  Investigator archetype path (E2.13, D-28); the three monster caster classes are P-8, STC-47.
- **The Spells tab's first sentence denied the per-day numbers shown under it** (E8.13).
- **The 0.45 version bump had not reached the publish stamp, the version test and the label fixtures** (C4); the
  "retire in 0.46" markers now say 0.47 (C2).
- **The UI smoke runner passed a row whose native folder pick landed outside the run's data root** (C5); it now
  fails it.
- **The Starfinder rule package held two files the converter does not write** (E6.10); the package is again what
  the converter writes, and `verify.sh --quick` runs the corpus sweep and the rule package checks when `data/`
  differs from the fork point.

## Operational Notes

- `docs/stc/current-release.json` names tranche 45 and this file; `apps/desktop/package.json` and `tauri.conf.json`
  are `0.45.0` (R-1). The publish workflow stamps `0.45.<run>` (R-2).
- **`scripts/verify.sh`** has 51 stages, 40 in `--quick` (R-9). New: `slow-list-check`, in `--quick` (C4: a slow test
  that is not listed in `scripts/slow-tier.tsv` fails the gate). The slow tier lists 99 root and 277 desktop tests (R-10).
- **Tests go through one door:** `scripts/run_tests.sh -- <command>` takes a free test guest and runs locally only
  when both are held or do not answer (C3). The guests have no display server: a UI smoke run sets
  `RUN_TESTS_GUESTS=` (retrospective §5 item 3).
- **New helpers:** `scripts/wait_for.py` (a wait that refuses a missing target and always has a limit, E0.1); a
  `busy` mark in timing JSON (E0.2); the censuses under `scripts/` (book, class spell list, multiclass member,
  `.pcg` line, equipment name, class feature).
- **Before a UI smoke run in a worktree,** make the corpus bundle (`node scripts/gen-corpus-bundle.mjs`); the
  runner does not check it (retrospective §4).
- **`verify.sh --release` leaves its retro event as an untracked file in `.worktrees/release-check`;** move the
  line to the caller's shard and remove the file before the next release check (retrospective §5 item 9).
- The retrospective is `docs/retro/abilities-feedback-retrospective.md`.

## Verification Evidence

- Final acceptance (E7.1): `bash scripts/verify.sh --release -j 6 --show-actuals` at `aac8273fdf`, `RESULT: PASS`,
  51 of 51 stages: root-lib 3,284 passed, root-full 6,969, ingest-full 1,856, desktop 1,578, slow tier 99 + 277,
  frontend 231 of 231 files, clippy 0 warnings in three crates, 0 `test result: FAILED` lines, no `stale`
  baseline note. 38 of 38 UI smoke rows green in one run. Details:
  `artifacts/epic_7/E7.1_cycle_receipt.md`, `artifacts/epic_7/e7.1/verify_release.log`.
- Each epic's merge check ran its gate (G-E0 – G-E8) on the full gate with the slow tier: E2.MC at `61b2d70b4a`,
  E3.MC, E6.MC and E8.MC at `4568fd029b` (`progress.md` "Summary").
- `python3 tools/release/resolve_release_notes.py --repo-root .` prints this file's path, and
  `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path <that path>` reports `"status": "ok"`
  (E7.2 receipt).

## Known Issues

- **The UI smoke rows cannot run on a test guest** (no display server); the door sends them there when a guest is
  free (retrospective §2).
- **A worktree's generated corpus bundle can be older than `data/`**, and the smoke runner does not notice; rows
  then read old data (retrospective §4).
- **Committed census files are photographs:** E0.6, E0.8 and E0.9 have a `--check` that no gate stage runs; E0.8
  and E0.9's `--check` exits 1 today by design (their rows are the import's work, STC-47).
- **Not tested:** macOS and Windows builds and installers before the publish run after the merge.

## Not in this release

The import and the rest of Starfinder moved to STC-47 (operator, 2026-12-05; `decisions.md §15`).

- A PCGen import can still end in "Import failed".
- An imported sheet does not agree with PCGen on every value: 10,735 differences at card E3.16
  (`cat tests/fixtures/pcg_characters/difference-count.txt`; R-4). The comparison still only goes down.
- Adventurer's Armory 2 and Melee Tactics Toolbox are not in.
- Drizzt Do'Urden is not in.
- 27 Starfinder choice sites are still open: 17 picks (E6.4's remainder) and 10 skill-rank rows (E6.5) (R-8;
  `../stc-47-intake.md` item 10).
- The Cyberpunk RED choice gaps (role sub-choices, cyberware removal, the deck and housing saved; cards E6.6 – E6.9)
  moved out of this package on 2026-12-04, to the Cyberpunk RED pack's own repository (`forward-scope-register.md`
  P-7).
- Monster caster classes (Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane)) cannot be picked (P-8, STC-47).
- Tree views and the Stacks and Cost columns on the Abilities tab, and layout polish of the 0.43 screens, wait for
  the operator's hands-on round (P-1, P-2).

## Figures

- **R-1** Desktop manifest versions: **0.45.0,0.45.0**.
  `grep -h -m1 '"version"' apps/desktop/package.json apps/desktop/src-tauri/tauri.conf.json | awk -F'"' '{print $4}' | paste -sd,`
- **R-2** Stamp lines `VERSION="0.45.` in the publish workflow: **1**.
  `awk '/VERSION="0\.45\./' .github/workflows/publish-tester-release.yml | awk 'END{print NR}'`
- **R-3** Kanban rows, rows `complete`: **91 88** at the E7.2 commit (E7.3 – E7.5 open).
  `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {n++; if ($5 ~ /^ complete *$/) c++} END{print n, c}' docs/stc/stc-45-abilities-feedback/kanban.md`
- **R-4** Test characters made in PCGen / differences with PCGen at E1.7 and now: **55 / 10,818 → 10,735**.
  `find tests/fixtures/pcg_characters -name '*.pcg' | awk 'END{print NR}'`;
  `git show 325c0fa0db:docs/stc/stc-45-abilities-feedback/artifacts/epic_1/difference-table.tsv | awk 'NR>1' | awk 'END{print NR}'`;
  `cat tests/fixtures/pcg_characters/difference-count.txt`
- **R-5** Lines naming `UNREACHABLE_CARDS` under `src`: **0**.
  `git grep -n UNREACHABLE_CARDS -- src | awk 'END{print NR}'`
- **R-6** Lines naming the two switches in `apps src crates`: **4** (the old-file reader's, listed in E2.8's
  receipt). `git grep -n -i 'ignoreFeatBudget\|ignoreAbilityBudget' -- apps src crates | awk 'END{print NR}'`
- **R-7** Source files importing CodeMirror, Lezer or marked / `package.json` lines naming them: **0 / 0**.
  `grep -rlE "from ['\"](@codemirror|@lezer|marked)" apps/desktop/src | awk 'END{print NR}'`;
  `awk '/@codemirror|@lezer|"marked"/' apps/desktop/package.json | awk 'END{print NR}'`
- **R-8** Starfinder census rows / open rows / open rows by kind: **285 / 27 / never offered 15, skill ranks 10,
  ability increases 1, other 1**.
  `awk -F'\t' 'NR>1' docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv | awk 'END{print NR}'`;
  `awk -F'\t' 'NR>1 && ($9=="cannot pick"||$9=="cannot change"){c[$2]++; n++} END{print n; for(k in c) print k, c[k]}' docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv`
- **R-9** `verify.sh` stages, full / quick: **51 40**.
  `bash scripts/verify.sh --list | awk 'NR>1 && ($2=="yes"||$2=="no"){n++; if($3=="yes")q++} END{print n,q}'`
- **R-10** Slow-tier tests, root and desktop: **99 277**.
  `awk -F'\t' 'NR>1{c[$1]++} END{print c["root"], c["desktop"]}' scripts/slow-tier.tsv`
- **R-11** UI smoke rows, now / on `develop`: **252 / 238**.
  `python3 -c "import json;s=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'));print(len(s['rows'] if isinstance(s,dict) else s))"`;
  the same over `git show origin/develop:apps/desktop/scripts/ui-smoke/spec.json`
- **R-12** Test units = inventory rows: **1,368**. `python3 scripts/test_inventory.py check`

## Does not cover

- R-3 changes when E7.3 – E7.5 land; it is pinned to the E7.2 commit.
- R-4 counts the committed test set of 55 characters only; a character outside it can differ in ways the set does
  not exercise. The 10,735 rows are by mechanism in the retrospective §1.1.
- R-8 counts the sites the Starfinder census lists; a choice the census does not list is not counted.
- The user-visible changes above rest on each epic's merge check and the E7.1 release check; this file was not
  re-checked against a fresh build.

## Update Eligibility

Update eligibility is set at publish time by the release manifest (`tools/release/check_release_manifest.py`).
This document does not decide it. The first tester publish of 0.45.x comes after the merge of `tranche-45` into
`develop`; the repo keeps `0.45.0` until the workflow stamps `0.45.<run>`.
