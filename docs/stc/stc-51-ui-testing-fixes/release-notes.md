---
bundle_id: STC-51
slug: ui-testing-fixes
status: final; written at closure E8.2 (CODEX-470); the pull request check and the build after the merge are the test evidence
---

# STC-51 Release Notes

Version 0.51.<build> (`decisions.md` D-9). E8.2 moved the version files from 0.50.0 to 0.51.0 and `docs/stc/current-release.json`
to tranche 51.

## Summary

STC-51 fixes what the operator found in UI testing: 16 intake items
(`awk '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md | wc -l`), two rulings and four answers, plus six cards the operator
let in. The plan holds 63 cards (`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count']['all'])"`); the state of each is in `progress.md`, "Status matrix". The screen-test
set ran once on the final code: `artifacts/E8/screen-test-run.md`.

## What changed for a player

```json player-changes
[
  {"system": "rule-packs", "since": "0.51.209", "text": "A character of a rule pack is now in the same Load list as every other character, with a preview, Load, Delete, Clone, Export and Import."},
  {"system": "rule-packs", "since": "0.51.209", "text": "A rule pack's own printed form can now show dots, boxes or crosses that the app draws on the page."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Import from PCGen is closer to the source: item bonuses are not counted twice, and templates, traits, awards, charged items and weights land where they belong."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "The attack lines show every attack of a full attack, and each range band with its distance and its number."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Exotic weapons, weapon feats, two-handed grips and attacks with a weapon and a shield follow the rules more closely."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Skill bonuses of one type no longer stack by mistake, and the Skills panel shows every rank its total counts."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Every class of the Advanced Class Guide gives its class-skill bonus, also to a multiclass character."},
  {"system": "starfinder-1e", "since": "0.51.209", "text": "An award of a skill rank on a skill you choose now counts as a rank."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Languages are in one field that wraps, in the Skills panel and in the Biography tab. The printed sheet lists them in the Bio section."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "The printed sheet gives the rules text of every feat, full attacks with range bands, and your weapons: the unarmed attack and those in hand on page 1, the others you wear or carry in a pack on page 2."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Books are named by their titles, not by codes, in the equipment, spell, feat and intelligent item lists and in the spell picker."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "A character with both grit and panache shows one combined pool, on the screen and on the print."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "The create form lets you pick a weapon feat, and asks for its weapon there."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Changing tabs on a loaded character is much faster. Right after a character opens, the first click on a tab can wait some seconds."},
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "The Gear tab opens much faster. A character from an older build opens more slowly once, while its loose gear is moved into place."}
]
```

## User-Visible Changes

- **One Load list.** A saved rule-pack character is a row in the same list as every other character: one sort order,
  one date format, a preview, Load, Delete (asks first), and Clone, Export and Import
  (`docs/architecture/desktop-app.md`, "Character flow"; `docs/architecture/persistence.md`).
- **Rule-pack forms can draw marks.** A pack's form map may hold `marks`: dots, boxes or crosses the app draws at a
  page position, with no form field behind them (rules 1.2, `docs/packs/sheet-layout.md`). A rules 1.1 pack loads
  unchanged.
- **Import.** An item's own modifiers are not attached twice; stock PCGen lines land as what they are (templates, traits,
  favored class, placeholders, region, a charged item); GM award lines become the Misc sub-tab's GM awards, once per time
  taken, and a `+1 Skill Rank` or `Add Language` award takes a pick (a skill, a language); item lines land as what they
  are (a darkwood buckler's weight, the coin shot, a uses-per-day part, an ioun stone is slotless and unlimited); the
  skill points left match PCGen's total on both samples.
- **Weapons and attacks.** Each attack of a full attack is on the attack lines, and a range band is a distance and a value;
  Exotic Weapon Proficiency in a weapon makes it one-handed and lets the estoc take finesse and Slashing Grace; a weapon
  feat picks from its own list and its weapon pick is forced (the estoc for Exotic Weapon Proficiency); a weapon held
  in two hands keeps 1.5 times Strength; attack lines for a weapon and a shield in hand, a light crossbow and a pepperbox
  rifle match PCGen's.
- **Skills.** Bonuses of one named type on a skill do not stack; a `+1 Skill Bonus` award is a bonus, not a rank; a
  `-1 Skill Rank` award takes a rank away; the Skills panel shows the ranks its total counts, a GM award's rank included;
  every class of the Advanced Class Guide gives its class-skill bonus, and a multiclass character gets it from every
  class it holds; a Starfinder skill rank award on a chosen skill is a rank.
- **One Languages field** that wraps, in the Skills panel and the Biography tab; the printed sheet puts the languages in
  the Bio section.
- **Print.** Every feat prints its rules text; the skills table has no "Total" caption; a weapon line carries the full
  attack and the range bands; page 1 lists the unarmed attack and the weapons in hand, page 2 the other weapons that are
  equipped or in a pack.
- **Book titles** on the equipment, spell, feat and intelligent-item screens and in the spell picker come from the book
  data, not from a code.
- **Grit, panache and luck.** A character with more than one of grit and panache shows one combined pool line on the
  sheet and on the print. The line's number is the pool's size, the sum of each held pool's limit (D-82). A gunslinger's
  grit limit has a minimum of 1, where PCGen has none (D-82): on the second sample (Swashbuckler 10 / Gunslinger 1) the
  line reads 7 where PCGen prints 6, and the check holds that row as a ruled PCGen difference (the figures: `grep -n 'combined' docs/stc/stc-51-ui-testing-fixes/artifacts/epic_9/E9.26_cycle_receipt.md`). A panache figure counts the
  race's favored class bonus, `floor(picks / 4)` (E9.27, `artifacts/epic_9/E9.27_cycle_receipt.md`).

## Speed

- A tab switch on a loaded character is under 1000 ms: 3 of 3 limited rows green, 0 of 159 judged clicks over the limit,
  worst 480 ms (`grep -n 'Judged clicks' docs/stc/stc-51-ui-testing-fixes/artifacts/E7/tab-switch-guard.md`, E7.7; the page holds the command that gives each figure). The guard is
  `apps/desktop/scripts/ui-smoke/tab-timing.json`.
- Opening a character computes the sheet once; the catalogs load once per app run; character and catalog commands run off
  the main thread; the Traits sub-tab builds 40 rows at a time (1719 before, 40 after, a click counted in a test; `grep -n '1719' docs/stc/stc-51-ui-testing-fixes/artifacts/epic_7/E7.10_cycle_receipt.md`).
- **A click on a data tab in the first seconds after a character loads waits until the load's background work is done.**
  After a load the app makes the tab answers ready; that work took 3283, 6715 and 7928 ms on the three characters of the
  engine timing, one release-build run each on a shared host, so "3 to 8 s" is the range of those three figures and not a
  bound (`grep -a ready_tab_answers $HOME/e7-8-engine-after.log`, a log on the measuring host; `decisions.md` D-74). This
  is load time, which the operator accepts (intake item 11, "I get it taking several seconds to load the character").
  Nothing is built for it.
- **The Gear screen's one-time move of loose gear now runs when a character opens, behind a loading note, and only for a
  character whose move is not yet saved.** This makes that one open slower. Measured on the development build of the
  screen tests, one run each: the heavy row opened in 9278 ms before and 16868 ms after, the committed row in 1660 ms
  before and 3116 ms after; the default row has nothing to move
  (`grep -a 'TAB-TIMING.*| open (Load)' $HOME/smoke-stc51-e7-9.after2.log $HOME/smoke-stc51-e7-9.after3.log`,
  `decisions.md` D-80). A second load of the same character opens in 231 ms (heavy) and 272 ms (committed)
  (`grep -a 'TAB-TIMING.*| open (second load)' $HOME/smoke-stc51-e7-9.after3.log`). The move itself took 1693 ms (committed)
  and 12325 ms (heavy) (`artifacts/epic_7/E7.9_cycle_receipt.md`, "Figures"). The first Gear visit after a load was 35284,
  2377 and 12785 ms before (E7.8's run) and is 157, 145 and 142 ms after (`progress.md`, status matrix, E7.9). Each
  figure is one run on a shared host. A failed move shows its error, and the Close button stays beside the loading note
  (E7.11).

## Defects Fixed

- The create form's Feats dialog refused every weapon feat, so the forced weapon pick never showed (CODEX-520); the
  sheet's Add Feat weapon step kept showing the feat list (CODEX-522); level up no longer offered Aldori Swordlord, which
  broke a prestige gate's skill words (CODEX-523); a weapon feat picked with no weapon yet gave three "Failed to load the
  draft preview" errors (CODEX-524). All four were found by the screen run and fixed in E8.1 (receipt
  `artifacts/epic_8/E8.1_cycle_receipt.md`).
- The totals check reads every operator sample and fails on a difference its open-work list does not hold (E0.1).
- The root-writer mirror scan reads the live code after a file's first test module (E9.12).

## Operational Notes

- The build stamps `0.51.<run number>` (`grep -n 'VERSION=' .github/workflows/publish-tester-release.yml`).
- The retrospective is `docs/retro/stc-51-ui-testing-fixes-retrospective.md`.

## Verification Evidence

The pull request check is the gate (`AGENTS.md` rule 10). No release check and no local full suite ran at closure. The one
long local run is E8.1's screen-test set (`artifacts/E8/screen-test-run.md`). E8.2's own runs: the version files'
frontend tests (7 of 7 files), 54 release-tool and workflow tests, and `cargo metadata --locked` on the desktop crate
(`artifacts/epic_8/E8.2_cycle_receipt.md`).

## Known Issues

Not fixed in this package:

- **The luck pool has no points figure and is not part of the combined grit, panache and luck pool** (CODEX-516).
- **Some converted prerequisites that count held records cannot be met: 51 gates ask for at least N of fewer than N
  terms** (CODEX-517). Count: the walk in the card's description (`get_issue CODEX-517`), run at this head over
  `data/sheet_rules`, prints `51 gates in 21 files`. The card says 23 files; the walk counts a file name once however
  many folders hold it, which is a guess at the difference. The 51 gates agree.
- Both moved to the next package's intake by the operator on 2026-12-30 (tag `STC-52-intake`; `decisions.md` D-84).
- **Two screen-test agent names can share one display, and the second run then drives the first agent's app**
  (CODEX-521). Use agent names whose display numbers differ (`driver.displayNum()` in the screen-test harness derives it from the name).
- The test broker's lease drops a connection mid-run (CODEX-473); the fallback is the door on the host.
- Rows ruled PCGen differences stay as the operator ruled them under `decisions.md` D-42,
  D-47, D-60, D-61, D-72 and D-82.

## Update Eligibility

Apps on 0.45 or newer read the new update files; this package changes no update file, channel file or update code
(`git diff --name-only origin/develop...HEAD | grep -iE 'updat|channel|release-manifest'` prints nothing). The update is
for testers on the alpha channel; the channel manifest is `docs/stc/stc-16/tranche-2.5/manifest.yaml`.
