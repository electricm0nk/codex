---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: forward-scope-register
date: 2026-12-06
status: authored, not launched
---

# STC-47 Forward-Scope Register

This file is the planning entry point. §1 – §3 sort the work that came **into** STC-47 from STC-45. §4 holds the
**planned capability deferrals** that go **out**: scope that is not in the Definition of Done
(`scope-draft.md §4`), each with a condition, a checker and an accepted cost
(`../../governance/deferral-revisit-doctrine.md`). §5 lists what is excluded. §6 lists what STC-48 receives.

**What can never be here:** a card of `kanban.md`, or any part of a Definition of Done row that the run did not
finish. That is a blocker (`../../governance/blocker-closure-doctrine.md`). No cycle adds a row; only the operator
moves scope into this file. E7.1 re-checks every condition below and writes the result in its receipt.

Every command runs from the repo root on `tranche-47` at `b7de7a56a5`. `S` is `docs/stc/stc-45-abilities-feedback`.

## §1 Committed (came in with a handoff)

| Item | From | Where here |
|---|---|---|
| The PCGen import: STC-45's Epic 4, 28 cards, none started (`awk '/^### E4\./{n++}END{print n}' $S/epic-breakdown.md` prints 28) | operator, 2026-12-05: *"Move all of e4."* (`../stc-47-intake.md` item 9; `$S/decisions.md §15`; STC-45 deferral P-9) | Epic E4 (36 cards: 28 moved, E4.13l and E4.13n split, three new); DoD rows 1 – 6 |
| The 26 scout plans for those cards (`ls $S/artifacts/epic_4/scout \| awk 'END{print NR}'` prints 26) | the same move. Leads, not evidence | each card's read step; `decisions.md §4` |
| The difference table: the committed ceiling of 10,735 rows (`cat tests/fixtures/pcg_characters/difference-count.txt`) | STC-45 Epic 1 and card E3.16 | E0.3 re-derives it; E4.13 closes it at 0; DoD row 1 |
| The three monster classes: Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane) | operator, 2026-12-05: *"Move to stc-47. We do want characters to play monster classes but it isn't a priority"*; scope of 2026-12-06: "Keep the first 3 in 47" (`../stc-47-intake.md` item 8; STC-45 deferral P-8) | Epic E5; DoD row 7 |
| The rest of Starfinder: the 27 open census rows of 219 choice rows (`awk -F'\t' 'NR>1{n[$9]++}END{for(k in n)print n[k],k}' $S/artifacts/epic_6/sf-choice-census.tsv`): 10 skill ranks, 15 never offered, 1 other, 1 ability increase | the same ruling of 2026-12-05; skill ranks ruled "Creation + sheet" on 2026-12-06 (`../stc-47-intake.md` item 10; STC-45 deferral P-10) | Epic E6; DoD row 8 |
| The ten rulings on the rule differences: Q-E1.7-1, -3, -7 are fixes, Q-E1.7-11 adds a data record, six are `ruled` rows | operator, 2026-12-06 (`decisions.md §2`) | E4.13n1 – E4.13n5 |
| The two refused files: both made to work | operator, 2026-12-06: "Make both work" (`decisions.md §1.6`) | E4.13l1 (via E5.4), E4.13l2 (via E6.4a) |
| The graphify refresh the STC-45 closure left open (STC-45 deferral P-11) | operator, 2026-12-06: *"I think we can defer graphify updates until after stc47 or 48"*. Not deferred here: this package's closure runs it, last | E7.4; DoD row 12 |
| Retargeting every "retire in 0.47" note to 0.48 | operator, 2026-12-06 (`decisions.md §1.5`); STC-45 card C2 did the same for 0.46 | C1; DoD row 9 |

## §2 Structurally implied

| Item | Why it is required | Where here |
|---|---|---|
| The instruments STC-45 built, read again at this base | the comparison and the difference table were made on `tranche-45`; the three shapes the comparison skips and every row's owner must be known before a card is priced | E0.3, E0.4 |
| The monster class, kit class and racial-hit-dice count | the scope of "the three" is only a boundary if the rest is counted; the later package is sized from it | E0.1 |
| The missing-trait count | row 1 of the Definition of Done names it; Q-E1.7-11 added one trait and the test set may name more | E0.2 |
| A run plan with a measured projection | no run may pass 7 days without a re-plan (standing rule) | E0.P |
| The Dragon racial class, the Gold Dragon race and its age kit | `pf_goldielocks` cannot import with 0 rows without them (`decisions.md §4`, D-2) | E5.4, then E4.13l1 |
| Save keys on the drone's picks | the drone file cannot import onto its mechanic until the picks can be saved | E6.4a, then E4.13l2 |
| Three cards for the 489 rows no open card owned (E4.13o, E4.13p, E4.13q) | their STC-45 owner cards are closed; a row with no open owner cannot reach 0 (`decisions.md §4`, D-8) | E4.13o – E4.13q |
| A test that gives 2 ranks in Profession (Dancer) at creation | ten battleflower archetypes cannot be taken at creation today | E6.5 |
| Shared-file rebases with STC-46 | both packages write the `main.rs` handler list, the test inventory and the UI smoke spec (`scope-draft.md §6`) | `decisions.md §8`; C0 |
| The closure cards of the chassis: scan, notes, architecture docs, graphify, PR | nothing else opens the PR; the sweep is a standing rule | E7.1 – E7.5 |

## §3 Candidate (named by STC-45, built here only if a measurement says so)

| Item | Condition that makes it a card | Checker |
|---|---|---|
| Haste, two-weapon fighting and natural attacks in the printed iterative attack lines (STC-45 deferral P-6) | the widened comparison (card E0.4) or a card E4.13 pass shows a difference on a committed character. Today the table names none: `awk 'tolower($0)~/haste\|natural attack/{n++}END{print n+0}' $S/artifacts/epic_1/difference-table.tsv` prints 0 | E0.4; E4.13 (its receipt names the result). If found, it is a card under E4.13, never a row in §4 |
| Monster and kit classes past the first three that the pinned data holds | E0.1's count is above 0 | E0.1 commits the count; E7.1 files it in `../stc-48-intake.md` (§4 row F-3) |
| Rule differences found after E1.7 (Q-5 of `decisions.md §7`) | none now: the operator ruled all four on 2026-12-06, each as the lead default (`decisions.md §7.5` – `§7.8`); Q-5c makes 2 `ruled` rows (`§2.11`), not a card | `progress.md ## Operator replies`; E4.13h, E4.13k, E4.13d, E4.13j apply the rulings |

## §4 Planned capability deferrals going out

| ID | Capability | Why it is not in the DoD | Condition | Checker | Accepted cost |
|---|---|---|---|---|---|
| F-1 | The 121 first-party PF1e books we lack, of 158 book rows | operator, 2026-12-06: "Import now, books to 48" (`decisions.md §1.3`). Earlier ruling it rests on: *"anything missing is a huge bug"* | the operator opens STC-48: `test -d docs/stc/stc-48-*/ && echo opened` prints `opened` | E7.1 (once): runs the command and the census count `awk -F'\t' 'NR>1 && $1=="paizo"{p++; if($4=="none")u++} END{print p,u}' $S/artifacts/epic_0/book-census.tsv` (→ `158 121`), and carries the 121 as an open item in its receipt; the operator at the next scoping session | those books stay missing. An item from a book we lack imports as the player's own item with its numbers (E4.9) and is listed under "Import Errors" |
| F-2 | Removing the `release_notes_path` label and the other legacy wire values (`STC-CODEX-SD-16`, `codex-tranche-2-5`, the labels `tranche-2.5` and `sd-16-e8`) | operator, 2026-12-06: *"My testers are not upgraded yet. I don't want to break the upgrade thing yet."* (`decisions.md §1.5`) | the testers are on 0.45 or newer, **stated by the operator** in the STC-48 `progress.md`. Not met on 2026-12-06 | STC-48's first card, before any card of items 1 and 3 runs. E7.1 checks the six legacy values are still listed: `git grep -n -i 'STC-CODEX-SD-16' -- scripts \| awk 'END{print NR}'` ≥ 1 | the old label and values stay in the update files and the guard's list. Installed apps of 0.43 and older keep working |
| F-3 | Monster classes, kit classes and racial-hit-dice races past the first three | operator, 2026-12-06: "Keep the first 3 in 47". The rest go to a later package, sized by the count | E0.1's count is committed and the operator opens the package | E7.1 files the item in `../stc-48-intake.md` with the count and its command; the operator at the next scoping session | those classes are not playable |
| F-4 | The Pathfinder folder move (data under `data/pathfinder-1e/`) | STC-46 deferral L-2: after L-1, or when STC-47 closes, whichever is later (`../stc-46-rule-packs/forward-scope-register.md §3`) | STC-47 has closed: E7.5's `develop` publish is green on all three OSes and the G-12 and G-13 gates pass after the last tree is removed | the lead, at its final step (`workflow-instruction.md §11` step 9), after that run passes: it writes the date of that run in this row and tells the operator once. E7.1 does not record it, because E7.2 – E7.5, the merge and the publish watch run after E7.1 and can still raise a blocker. STC-46's own checker owns the move after that | Pathfinder data stays directly under `data/` |
| F-5 | The choice gaps of Pack B's game (the four cards STC-45 E6.6 – E6.9 held; STC-45 deferral P-7) | operator, 2026-12-04: the Pack B work moves to its own repo (`../stc-47-intake.md` item 7). Not this repo's work | the receiving session confirms it read the four cards, and the operator or E7.1 writes the line `Pack B receipt confirmed <date>` under `../stc-47-intake.md` item 7: `grep -c 'Pack B receipt confirmed' docs/stc/stc-47-intake.md` prints 1. It prints 0 today; the confirmation is **not** in hand | E7.1 asks the operator and, if confirmed, writes that line. The item stays open here until the receipt is confirmed | a saved role sub-choice is not shown or printed; cyberware cannot be removed; a built deck and housing are not saved |
| F-6 | Pathfinder 1e books of other publishers | operator, 2026-12-06: *"The non […] books need their own repo and will use the packaging system."* They become add-on packs in a private repo on the STC-46 pack system | not this repo's work. If the operator moves any of it back, it is a new scope ruling | the operator. E7.1 lists it as "not ours" | those books are not in this app |

Rows F-1 to F-3 each name a package that does not exist yet. That is why each condition is a state the operator
creates and each checker is a named card or a named session.

## §5 Excluded from this scope

| Item | Where it went |
|---|---|
| Retraining and replace-a-pick (STC-45 P-5) | ruled out by STC-45 (`$S/decisions.md §2`), not postponed. A player removes and adds by hand. It stays STC-45's and is not reopened here |
| Tree views and the Stacks and Cost columns on the Abilities tab; layout polish of the SD-43 screens (STC-45 P-1, P-2) | wait on the operator's hands-on round, as written there (`$S/forward-scope-register.md §4`). Not an STC-47 deferral |
| Rule packs, the pack-defined build screens, the pack listing | STC-46 (`../stc-46-rule-packs/forward-scope-register.md`) |
| Pack A's content | its own private repo |
| Starfinder content outside the 27 census rows | not in this package. A new gap the census finds is a blocker or a card (row 8), never a row here |
| Rewriting git history | operator: *"I'm not going to sweat history."* |

## §6 What STC-48 receives

STC-48's intake held three items when this package was written. On 2026-12-13 §8 below added item 4 (the epic of
what STC-47 left) and E7.1 added item 5: `awk '/^[0-9]+\. /{n++}END{print n}' docs/stc/stc-48-intake.md` prints 5.
Anything else E7.1's scan finds that is not a card and not a blocker is a line of §8's packet R10.

| STC-48 item | What | Package action in STC-47 |
|---|---|---|
| 1 | Retire the `release_notes_path` label | C1 retargets every "retire in 0.47" string to 0.48 (DoD row 9). No removal here (F-2) |
| 2 | The 121 missing first-party PF1e books | E7.1 carries the count as an open item (F-1) |
| 3 | The other legacy wire values | the same as item 1 (F-2) |
| 4 (new, 2026-12-13) | The epic of what STC-47 left: 436 rows (R1 – R7), the 61 names (R8), review findings (R9, R11), the tail's run gaps (R10) | §8 below (`decisions.md` §7.13 – §7.15) |
| 5 (new, 2026-12-13) | Monster, kit and racial-hit-dice classes past the first three | E7.1 filed it, with E0.1's count and command (F-3; §9) |

STC-48 checks the testers' version before it runs items 1 and 3 (F-2).

## §7 No deferrals for STC-47 blockers

A card that cannot close is `blocked-escalated` in `kanban.md`, with an `## Open blockers` entry in `progress.md`.
That entry pauses the work. The package does not close over it, and E7.1 does not file it here.

**Exception, operator ruling 2026-12-12 (`decisions.md` §7.13):** the difference rows that batch 4 leaves move to
STC-48 as cards. The list is added below when batch 4 ends. A red test or a high review finding does not move.

## §8 The STC-48 epic: what STC-47 left (§7.13, §7.14, §7.15)

Copied from `artifacts/tail/triage-run-5.md` §4 (from "### Epic:" to the end of R10), with packet R11 added from
`artifacts/tail/review-run-5.md` §2. The same text is item 4 of `../stc-48-intake.md`. Paths outside the repo are
replaced by the repo copies in `artifacts/tail/`.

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
when the newest printing wins. The list is `docs/stc/stc-47-pcgen-import/artifacts/tail/d51-names.tsv` (the repo copy of the batch-4 list)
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
| UI smoke rows `import-errors-section`, `import-report-decline`, `load-restore-starter-characters` (STC-47 E4.4, E4.5, E4.12) | not run: the test guests have no Xvfb (`which Xvfb xvfb-run` printed nothing on test-01), and the door sends every run to a guest. STC-47 E7.1 ran them once on the build box (2026-12-13): the app launched under Xvfb but no UI probe report arrived within 180000 ms, all three `not-run` | guest set-up (operator), or `scripts/run_tests.sh` routing ui-smoke to a box with Xvfb | `RUN_DESKTOP_AGENT=<agent> node scripts/ui-smoke/run.mjs --only import-errors-section,import-report-decline,load-restore-starter-characters` from `apps/desktop` passes |
| The imported seventh starter does not seed in a fresh data root (found by STC-47 E7.1's smoke run, 2026-12-13) | the launch log reads `Failed to seed default character: ... did not compute` with three gear modifier warnings (a material and two weapon special abilities "not offered" on their base items); the fresh root held 6 characters, not 7. The cargo `starter_seed` tests passed in STC-47 run 5; why the launched app differs was not traced | `apps/desktop/src-tauri/src/character_hub.rs` (the imported starter) and the modifier offer lists | a fresh data root holds 7 characters at launch; the row `load-restore-starter-characters` passes |
| Local sample reads (STC-47 E4.4 `pcg_sample_dir_import::every`, E4.6's 38 samples, E4.7's potion names) | not run: no sample folder on the box (`CODEX_SAMPLE_DIR` unset) | operator supplies the folder | `CODEX_SAMPLE_DIR=<dir> python3 -I scripts/pcg_line_census.py --check` exits 0 with `sample_files=38`; the cargo sample test passes |
| `scripts/reclaim.sh` does not scan `~/cargo-target` | a dry run on test-01 would free 1.3KB while 53G sat in build folders of merged trees (retro `disk-full`, 2 events) | `scripts/reclaim.sh` + its selftest | a reclaim selftest case lists a build folder of a merged tree |
| The door's lock limit (14400 s) is shorter than a full run (20521 s, run 5) | retro `door-lock-limit-shorter-than-full-run` | `scripts/run_tests.sh` | the limit covers a full run, or a full run renews its lock; a test in `scripts/tests/test_run_tests.py` |
| A slow stage run through the door writes its per-test log to the guest's `/tmp` | the failing tests could be read only on that guest (retro incident, STC-47 `artifacts/tail/merge-run-5.md`) | `scripts/verify.sh` (slow stage) | the stage log names each failed test |
| A label shadows a slug in the feat prerequisite index | 6 variant-book feat names: the gate of the real feat is never checked. A `shortcut:` line skips them in the new test (STC-47 `artifacts/tail/merge-run-5.md` §4) | `src/rules_core/pilot_compute/feat_prereqs.rs` (R8's file: run after R8 or inside it) | the `shortcut:` line is gone; the Fighter catalog count is re-pinned with its command |
| 21 names where the variant feat wins over the original (packet B notDone, STC-47 `artifacts/tail/merge-run-5.md` §4) | a lead ruling | `src/rules_core/sheet_rule.rs` (R8's file) | ruled in `$E/d51-names.tsv` or a sibling list |
| Not checked in STC-47 | whether the operator-file test and the oracle pilot parity tests compared or skipped on the guest; `verify.sh --release` | none (runs) | the test log shows a compare line; `--release` passes |
| `verify.sh --release` leaves its own tree dirty, so the next release check refuses (found by STC-47 E7.1, 2026-12-13); the STC-47 release check passed 40 stages, 0 failed, and was stopped in its slow stage by the operator (STC-47 decisions §7.16) | the fix: at its end verify.sh calls `emit_retro_event`, which runs `$SCRIPT_DIR/retro.py`; in a release check SCRIPT_DIR is the release tree, so the event lands in its `docs/retro/events/<actor>.jsonl`. In the `--release` branch, before `exec bash "$RELEASE_TREE/scripts/verify.sh"`, send the event to the caller's tree (an events-dir variable for retro.py, added if it has none). One-off cleanup (operator only): copy the event line into `docs/retro/events/stc46-e7.1.jsonl` on a branch, then `git -C .worktrees/release-check checkout -- docs/retro/events/stc46-e7.1.jsonl` | `scripts/verify.sh`, `scripts/retro.py` | a release-check selftest runs the release branch on a temp repo with retro on and finds `git -C <release tree> status --porcelain` empty; then a full `bash scripts/verify.sh --release` passes |

- **Size, tier:** S, sonnet for the scripts. The rulings go to the lead and the operator.

#### R11: the tail review's findings (T-1 to T-6)

The findings are in STC-47's `artifacts/tail/review-run-5.md` §2 (read-only review of `stc47/batch1` at `3dc9117b4c`).
STC-47 decisions §7.14 and §7.15 move all six here; T-1 is high and goes first. R11 may start with R1 to R6.

| Finding | Severity | What | file:line (at `3dc9117b4c`) | Scenario | Owner file |
|---|---|---|---|---|---|
| T-1 | high, confirmed by code reading | a mutation's response still computes the Armor Class from the second load, and the sheet shows it: the load is held only in `load_saved_character_and_weapon_copies_at_root` and `recompute_character_at_root`; every mutation command computes its snapshot with nothing held, so `carried_load` weighs with no sizes, pieces, weight overrides, containers or created items | `pf1_adapter.rs:1156` (`mutate_saved_character_gated_at_root`), `pilot_compute_corpus.rs:612`, `:1149-1155`; the AC tile `CharacterSheet.tsx:3963` | pf_Rogue (Halfling, 36.91 lb against a light limit of 37): open the sheet, AC 27, touch 20. Add a skill rank: the AC tile shows 24 while touch, flat-footed and the skills stay at the light load. Same shape, not traced to a screen: the create, clone and import responses (`character_hub.rs:2357, 2454, 9182`) and the draft preview's load (`:2284`) | `apps/desktop/src-tauri/src/pf1_adapter.rs` (hold `sheet_load_at_root` inside the mutation, or return the reloaded snapshot), `apps/desktop/src-tauri/src/character_hub.rs`; a test of a mutation's AC under a near-limit load |
| T-2 | medium, confirmed by code reading | the CMD row's own words state a class bonus its number does not hold, for the named armour R4-3 fixed: the headless path calls `worn_defense(input, None, encumbered)` and never gets the corpus fallback, the record's own mithral EQMOD or the base item; the corpus value replaces the headless value but the headless detail is kept | `src/rules_core/pilot_compute/combat.rs:1261`, `:1568-1585`; `pf1_adapter.rs:1005-1030` | Brawler 18 in Dwarven Plate: the words say +4 beside a value without it. Swashbuckler 14 in a mithral-by-EQMOD breastplate: the words leave out Nimble +3 and state a total 3 lower than the value. The twin tests (`class_shared_core.rs:4692`, `:4786`) pass `None` on both sides | `src/rules_core/pilot_compute/combat.rs` (pass the corpus, or read the corpus path's `WornDefense`) |
| T-3 | medium, plausible, needs a ruling | Feral Combat Training now resolves to a later publisher's different feat: `find("feat", "feral_combat_training")` moved from `ultimate_combat` (2011-01) to `ultimate_psionics` (2013-12); the benefit text differs and the newer record has none of the older one's `granted_by` entries | `src/rules_core/sheet_rule.rs:969-1007` (`BOOK_SOURCE_DATES`), `:1392-1404` (`find`) | a first-party character holding the feat prints the other publisher's benefit line; no test pins the text. Whether a bonus-feat pick reads the resolved record's `granted_by` was not traced | `src/rules_core/sheet_rule.rs` (R8's file: inside R8 or after it) |
| T-4 | low, confirmed | the onboarding checker's race places now key off our own output: it drops `race` from the oracle's kinds when `data/corpus/<book>/race` is absent (ruling D-52), so a book whose conversion wrote no race records is not faulted | `scripts/book_onboarding_check.py:202-203`; `scripts/tests/test_book_onboarding_check.py:127` | a book whose race records the oracle lists but whose conversion wrote none passes `race_corpus_books` | `scripts/book_onboarding_check.py` and its test |
| T-5 | low, confirmed | Recompute can now write the sets file: `sheet_load_at_root` calls `equipment_sets_at_root`, which saves a Default set for a save that has none; `recompute_character_at_root`'s doc says it never mutates | `apps/desktop/src-tauri/src/character_hub.rs:3146-3156`, `:6751-6753` | an old save opened by Recompute before any load gets a sets file written; no number changes | `apps/desktop/src-tauri/src/character_hub.rs` (after R6 and R9's R4-10 in the same lane) |
| T-6 | low, plausible | barding worn by the character now reads as armour: the new fallback reads a record's base item for any record lacking `Armor`/`Shield`, and barding records carry `['Barding', 'Mount']` | `src/rules_core/pilot_compute/class_shared_core.rs:1807-1850`; `src/saved_character/equipment_sets.rs:423-431` | a character who marks barding worn loses Brawler AC Bonus and the speed row slows; not checked whether the slot rules or the import allow it | `src/rules_core/pilot_compute/class_shared_core.rs` |

- **Size, tier:** M, opus. T-1 first; T-3 needs a lead ruling (with R8's).
- **Acceptance:** T-1 has a test of a mutation response's Armor Class under a near-limit load that fails before the
  fix and passes after; T-2 has a twin test that passes the corpus on the corpus side; T-3 is ruled in
  `$E/d51-names.tsv` or a sibling list; T-4, T-5 and T-6 each have a test or a recorded ruling. The full suite is green
  at one head.

## §9 E7.1's check of each deferral (2026-12-13, at `tranche-47` `d1284d48a1`)

Each condition of §3 and §4 checked once by its stated command (`../../governance/deferral-revisit-doctrine.md`).

| ID | Command | Prints | Result |
|---|---|---|---|
| §3 row 2, F-3 | `python3 -I scripts/oracle_harness/monster_class_census.py --check --tsv docs/stc/stc-47-pcgen-import/artifacts/epic_0/monster-kit-classes.tsv` (oracle env from `scripts/fetch-pcgen-oracle.sh --check --quiet`) | `all-pathfinder: monster-typed=54 kit-granted=20 racial-hit-dice=1869 either=1939 ... first-three-in-either=2`, exit 0 | count above 0: filed as `../stc-48-intake.md` item 5 (`grep -n -i 'monster classes, kit classes' docs/stc/stc-48-intake.md` -> 1 line) |
| F-1 | `test -d docs/stc/stc-48-*/ && echo opened \|\| echo not-opened`; the census awk of F-1 | `not-opened`; `158 121` | not met: STC-48 is not opened; the 121 books stay an open item (`../stc-48-intake.md` item 2) |
| F-2 | `git grep -n -i 'STC-CODEX-SD-16' -- scripts \| awk 'END{print NR}'`; `git grep -n -i 'retire in 0\.48' -- scripts src apps crates tools \| awk 'END{print NR}'` | `6`; `16` (and `0` for `0\.47`) | the six values are still listed and their notes say 0.48; the 0.48 decision recurs if the testers have not upgraded (`../stc-48-intake.md` items 1 and 3) |
| F-4 | not E7.1's | — | the lead records it at `workflow-instruction.md §11` step 9 |
| F-5 | `grep -c 'Pack B receipt confirmed' docs/stc/stc-47-intake.md` | `0` | not confirmed: the item stays open here |
| F-6 | — | — | not ours (the operator's) |
| §3 row 1 (iterative lines) | `awk 'tolower($0)~/haste\|natural attack/{n++}END{print n+0}' docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv` | `0` | not met by that predicate; the 8 rows of mechanism `natural-attack-as-a-gear-line` (`awk -F'\t' 'NR>1 && $5=="natural-attack-as-a-gear-line"' <same table> \| awk 'END{print NR}'`) are in §8 packet R7 |
| `decisions.md §10` rows 1, 2 | — | — | filed into `../stc-47-intake.md` item 9 |
